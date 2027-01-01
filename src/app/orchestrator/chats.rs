//! Managing the chat list: creation, switching, renaming, cloning,
//! copying the conversation, exporting it to a file, deletion, and saving the
//! draft.

use std::path::{Path, PathBuf};

use chrono::Utc;
use uuid::Uuid;

use crate::app::events::{AppEvent, FeedLanding};
use crate::entities::chat::FeedView;
use crate::features::export_command::ExportFormat;
use crate::features::profile_command::ChatSystemEdit;
use crate::shared::paths::typed_path;

use super::Orchestrator;

/// A path as the user should see it: absolute where that can be worked out, and
/// the path as given when it cannot (`canonicalize` needs the file to exist, so
/// this is called *after* the write — and on the failure paths it falls back
/// rather than hiding the name).
pub(super) fn display_path(path: &Path) -> String {
    std::fs::canonicalize(path)
        .map(|p| {
            // Windows' canonical form carries the `\\?\` verbatim prefix, which
            // is correct and unreadable; the user is going to paste this
            // somewhere.
            let s = p.display().to_string();
            s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
        })
        .unwrap_or_else(|_| {
            std::env::current_dir()
                .map(|cwd| cwd.join(path).display().to_string())
                .unwrap_or_else(|_| path.display().to_string())
        })
}

impl Orchestrator {
    /// Saves the input-box draft on the active chat (unsaved text). The write to
    /// disk is debounced (`mark_dirty`); `modified_at` is NOT touched — editing a
    /// draft shouldn't bump the chat up the list. See spec §11.7.
    pub(super) fn handle_set_draft(&mut self, text: String) {
        let Some(active_id) = self.active_id else {
            return;
        };
        // A transcript has no draft: its input box is not for typing.
        if let Some(chat) = self.chat_mut(active_id) {
            if chat.draft == text {
                return;
            }
            chat.draft = text;
            self.mark_dirty(active_id);
        }
    }

    /// Saves the feed's collapse state on the active chat (`Ctrl+T`/`Ctrl+O`).
    /// Same rules as the draft above: debounced write, `modified_at` untouched —
    /// folding a block away isn't a change to the conversation. See spec §11.3.
    pub(super) fn handle_set_feed_view(&mut self, view: FeedView) {
        let Some(active_id) = self.active_id else {
            return;
        };
        // A transcript shares its parent's collapse state — it is part of the
        // parent (spec §11.2), so `Ctrl+T`/`Ctrl+O` there fold the parent's blocks too.
        let active_id = self.parent_of(active_id).unwrap_or(active_id);
        if let Some(chat) = self.chat_mut(active_id) {
            if chat.feed_view == view {
                return;
            }
            chat.feed_view = view;
            self.mark_dirty(active_id);
        }
    }

    /// Stores whether the list shows a chat's sub-agent transcripts
    /// (`Ctrl+O` in the list, `/subagents` in the chat; spec §11.2).
    /// Like [`Self::handle_set_feed_view`]: the save is debounced and
    /// `modified_at` is left alone — folding rows away is not a change to the
    /// conversation. Unlike it, the target comes by id (the list toggles any
    /// row's chat); a transcript's id folds its parent's list, and the updated
    /// summaries go straight back out so an open list redraws.
    pub(super) fn handle_set_children_expanded(&mut self, id: Uuid, expanded: bool) {
        let id = self.parent_of(id).unwrap_or(id);
        if let Some(chat) = self.chat_mut(id) {
            if chat.children_expanded == expanded {
                return;
            }
            chat.children_expanded = expanded;
            self.mark_dirty(id);
            self.emit_chat_list();
        }
    }

    pub(super) fn handle_new_chat(&mut self, profile_id: Option<Uuid>) {
        let chat = self.new_chat_value(profile_id);
        let id = chat.id;
        if let Err(err) = self.storage.json().save_chat(&chat) {
            let _ = self.evt_tx.send(AppEvent::Error(
                self.ui_locale()
                    .tf("ui.err.chat_create_failed", &[("err", &err.to_string())]),
            ));
            return;
        }
        self.chats.insert(0, chat);
        self.emit_chat_list();
        self.activate(id);
    }

    /// `/greeting [N]` (spec §10): the active chat's opening swapped for its
    /// profile's next greeting, or its `n`th — 1 the main one, then the
    /// alternates in the card's order. Only while the chat holds nothing but a
    /// greeting, or nothing at all: once the conversation has begun, its
    /// opening is part of it.
    pub(super) fn handle_swap_greeting(&mut self, pick: Option<usize>) {
        let loc = self.ui_locale();
        let notice = |key: &str| AppEvent::Notice(loc.t(key).to_string());
        let Some(active) = self.active_id else {
            return;
        };
        let Some(chat) = self.chats.iter().find(|c| c.id == active) else {
            return;
        };
        let Some(profile) = self.profiles.iter().find(|p| p.id == chat.profile_id) else {
            return;
        };
        let greetings: Vec<&str> = profile
            .greeting
            .iter()
            .chain(&profile.alternate_greetings)
            .map(String::as_str)
            .filter(|g| !g.trim().is_empty())
            .collect();
        // A chat with a parked branch has been written in: a branch may
        // continue from the greeting, which a swap would replace.
        let only_a_greeting = chat.branches.is_empty()
            && match chat.messages.as_slice() {
                [] => true,
                [one] => one.role == crate::entities::message::MessageRole::Assistant,
                _ => false,
            };
        let event = if greetings.is_empty() {
            Err(notice("ui.greeting.none"))
        } else if !only_a_greeting {
            Err(notice("ui.greeting.started"))
        } else {
            let n = greetings.len();
            match pick {
                Some(k) if k > n => Err(AppEvent::Notice(loc.tf(
                    "ui.greeting.out_of_range",
                    &[("n", &k.to_string()), ("count", &n.to_string())],
                ))),
                Some(k) => Ok(k - 1),
                None if n == 1 => Err(notice("ui.greeting.only_one")),
                None => {
                    // Where the chat stands: what `/greeting` placed this
                    // session, else the greeting its text is, else the first.
                    let (char, user) = super::names_of_profile(profile);
                    let names = crate::features::persona_macros::Names {
                        char: &char,
                        user: &user,
                    };
                    let current = self.greeting_shown.get(&active).copied().or_else(|| {
                        let shown = chat.messages.first()?;
                        greetings.iter().position(|g| {
                            crate::features::persona_macros::names(g, names) == shown.text
                        })
                    });
                    Ok(current.map_or(1, |i| (i + 1) % n))
                }
            }
        };
        let target = match event {
            Ok(target) => target,
            Err(event) => {
                let _ = self.evt_tx.send(event);
                return;
            }
        };
        let count = greetings.len();
        let text = super::greeting_text(profile, greetings[target]);
        let Some(chat) = self.chat_mut(active) else {
            return;
        };
        chat.messages.clear();
        chat.push_message(crate::entities::message::Message::assistant(text));
        chat.modified_at = Utc::now();
        self.greeting_shown.insert(active, target);
        self.mark_dirty(active);
        // The chat is the greeting alone, and a greeting is read from its
        // first line (docs/research/feed-landing.md §3.2).
        self.activate_at(active, FeedLanding::Top);
        let _ = self.evt_tx.send(AppEvent::Notice(loc.tf(
            "ui.greeting.swapped",
            &[
                ("n", &(target + 1).to_string()),
                ("count", &count.to_string()),
            ],
        )));
    }

    /// `/system [text|reset|clear]` (spec §10): the active chat's **own**
    /// system message — the copy it took from its profile at creation, which a
    /// profile edit reaches only while the chat is not yet begun
    /// (`follow_profile_system_message`). Bare hands the text back as an
    /// editable command line; the rest replace it, and the note says what the
    /// next reply reads. The profile is never touched — `/profile system` is
    /// its route — and `modified_at` neither: the text is not conversation
    /// content, so the chat keeps its place in the list.
    pub(super) fn handle_chat_system(&mut self, edit: ChatSystemEdit) {
        let loc = self.ui_locale();
        let notice = |key: &str| AppEvent::Notice(loc.t(key).to_string());
        let Some(active) = self.active_id else {
            return;
        };
        let Some(chat) = self.chats.iter().find(|c| c.id == active) else {
            return;
        };
        let (text, key) = match edit {
            ChatSystemEdit::Show => {
                let event = if chat.system_message.trim().is_empty() {
                    notice("ui.system.empty")
                } else {
                    AppEvent::RestoreInput(format!("/system {}", chat.system_message))
                };
                let _ = self.evt_tx.send(event);
                return;
            }
            ChatSystemEdit::Set(text) => (text, "ui.system.set"),
            ChatSystemEdit::Clear => (String::new(), "ui.system.cleared"),
            ChatSystemEdit::Reset => {
                let Some(profile) = self.profiles.iter().find(|p| p.id == chat.profile_id) else {
                    return;
                };
                if profile.default_system_message == chat.system_message {
                    let _ = self.evt_tx.send(notice("ui.system.already_profile"));
                    return;
                }
                (profile.default_system_message.clone(), "ui.system.reset")
            }
        };
        let Some(chat) = self.chat_mut(active) else {
            return;
        };
        chat.system_message = text;
        self.mark_dirty(active);
        let _ = self.evt_tx.send(notice(key));
    }

    pub(super) fn handle_switch(&mut self, id: Uuid) {
        self.switch_to(id, FeedLanding::Tail);
    }

    /// Opens a chat with the feed **where the screen asked**
    /// ([`crate::app::events::AppCommand::OpenChat`], docs/research/feed-landing.md §3.2): the
    /// first row for a followed `chat://` reference, the place it was
    /// followed from on the way back.
    pub(super) fn handle_open_chat(&mut self, chat: Uuid, landing: FeedLanding) {
        self.switch_to(chat, landing);
    }

    /// Opens a chat **on a specific message** (a jump from a search hit). Same
    /// path as a plain switch — the landing rides along to the feed through
    /// `ChatActivated`, carrying the query so the feed can highlight it inside
    /// that message. See docs/history/chat-search-stage2.md §3 and §4a S3(b).
    pub(super) fn handle_open_chat_at(&mut self, chat: Uuid, message: Uuid, query: String) {
        // Where the message stands **now**, not where the results drew it:
        // they are a snapshot, and a branch may have been switched since.
        if self.open_at_parked(chat, message) {
            return;
        }
        self.switch_to(chat, FeedLanding::Jump { message, query });
    }

    /// Opens `chat` for a hit whose message is in one of its **parked
    /// branches** (*Search in parked branches*, research §10.3, the owner's
    /// H3): on its line, switching nothing, the feed where the branch leaves
    /// the line — the bubble that carries the variants mark — and a note that
    /// names the branch and says how to bring it onto the line. `false` when
    /// the message is not parked: the caller opens it as any other.
    ///
    /// A search is a look, and a look changes nothing in the chat. Which
    /// variant the conversation continues from stays what the person set.
    fn open_at_parked(&mut self, chat_id: Uuid, message: Uuid) -> bool {
        let Some((landing, note)) = self.parked_note(chat_id, message) else {
            return false;
        };
        match landing {
            Some(landing) => self.switch_to(chat_id, landing),
            // Nothing on the line to stand on (a detached tail). A jump is
            // still answered, the open chat included: the screen that asked
            // is waiting for this activation.
            None if self.active_id == Some(chat_id) => self.activate(chat_id),
            None => self.switch_to(chat_id, FeedLanding::Tail),
        }
        let _ = self.evt_tx.send(AppEvent::Notice(note));
        true
    }

    /// Where the feed goes for a parked `message` of `chat_id`, and the note
    /// that says which branch holds it — in the interface's language, by the
    /// address `/branch` lists the branch under.
    fn parked_note(&self, chat_id: Uuid, message: Uuid) -> Option<(Option<FeedLanding>, String)> {
        let chat = self.chats.iter().find(|c| c.id == chat_id)?;
        let place = chat.parked_place(message)?;
        let view = chat.branch_view();
        let path = view.path_of(place.first)?;
        let address = crate::entities::chat_branch::branch_address(&path);
        let loc = self.ui_locale();
        let note = match (place.detached, path.as_slice()) {
            (true, _) => loc.tf("ui.search.parked.detached", &[("address", &address)]),
            // Continues from the line: `/branch N K` reaches it.
            (false, [(number, variant)]) => loc.tf(
                "ui.search.parked.on_line",
                &[
                    ("address", address.as_str()),
                    ("number", &number.to_string()),
                    ("variant", &variant.to_string()),
                ],
            ),
            // Inside another parked tail: the list reaches it.
            (false, _) => loc.tf("ui.search.parked.nested", &[("address", &address)]),
        };
        // No query rides along: the message looked at is the line's own
        // variant of the place, and the match is not in it.
        let landing = place.leaves_at.map(|message| FeedLanding::Jump {
            message,
            query: String::new(),
        });
        Some((landing, note))
    }

    /// Opens a chat on its **first message matching `query`** (`Enter` in the
    /// chat list's content mode). Resolving the match needs both the index and
    /// the chat, so it happens here rather than in the widget; when nothing
    /// resolves the chat opens at its tail — a plain switch, not an error.
    pub(super) fn handle_open_chat_at_first_match(&mut self, chat: Uuid, query: &str) {
        let hit = self.first_match_in_chat(chat, query);
        // Nothing on the line, and the list kept this chat for a match in a
        // parked branch: open where that branch leaves the line, and say so.
        if hit.is_none()
            && let Some(parked) = self.first_parked_match(chat, query)
            && self.open_at_parked(chat, parked)
        {
            return;
        }
        let landing = hit.map_or(FeedLanding::Tail, |message| FeedLanding::Jump {
            message,
            query: query.to_string(),
        });
        self.switch_to(chat, landing);
    }

    /// The shared switch path. `landing` — where the feed stands once the
    /// chat is open ([`FeedLanding`]). `id` may name a sub-agent transcript,
    /// which opens read-only (spec §11.2).
    fn switch_to(&mut self, id: Uuid, landing: FeedLanding) {
        if self.active_id == Some(id) {
            // A plain switch to the open chat is a no-op, but a landing that
            // names somewhere still has to move the feed — re-emit so it
            // reaches it.
            if landing != FeedLanding::Tail {
                self.activate_at(id, landing);
            }
            return;
        }
        // Speech is stopped per the setting (on by default — otherwise you'd
        // suddenly be listening to a different chat). See spec §11.9.
        if self.config.tts.stop_on_chat_switch {
            self.stop_tts();
        }
        // If generation is running — cancel it (the partial reply is saved for
        // the original chat when the GenResult arrives). The one exception:
        // moving between the running turn's chat and its sub-agent transcript
        // (docs/subagent-live.md §3.5) — looking at the run is not leaving it.
        if !self.switch_within_turn(id)
            && let Some(token) = self.gen_state.request_cancel()
        {
            token.cancel();
        }
        self.unpark_if_cancelled();
        if self.view(id).is_some() {
            self.activate_at(id, landing);
            // A follow-up delivered while this conversation was not open is
            // answered now that the person is here (spec §9.3.6, F5 (i)).
            self.maybe_wake_followup(id);
        }
    }

    pub(super) fn handle_rename(&mut self, id: Uuid, title: String) {
        let title = title.trim().to_string();
        if title.is_empty() {
            return;
        }
        if let Some(chat) = self.chat_mut(id) {
            chat.title = title.clone();
            // Both manual routes (the list's `F2` editor, `/rename <title>`)
            // funnel here: from now on the automatic titling leaves this chat
            // alone (spec §11.2). Model-written titles never set this.
            chat.renamed_manually = true;
            self.mark_dirty(id);
        } else if !self.with_child_mut(id, |run| {
            // A transcript is renamed by the same two routes, with the same
            // consequence; the parent's `modified_at` is left alone — a rename
            // is not a conversation change (the draft's rule).
            run.title = title.clone();
            run.renamed_manually = true;
        }) {
            return;
        }
        self.emit_chat_list();
        let _ = self.evt_tx.send(AppEvent::ChatRenamed { id, title });
    }

    /// A list operation a sub-agent transcript cannot take (delete, clone):
    /// says so in the list's status area and names the routes that do
    /// remove one (spec §11.2, docs/lessons.md §4).
    fn refuse_on_child(&self, id: Uuid) -> bool {
        if self.parent_of(id).is_none() {
            return false;
        }
        let _ = self.evt_tx.send(AppEvent::ChatListError(
            self.ui_locale().t("ui.chatlist.err.child_locked").into(),
        ));
        true
    }

    pub(super) fn handle_clone(&mut self, id: Uuid) {
        if self.refuse_on_child(id) {
            return;
        }
        let Some(src) = self.chats.iter().find(|c| c.id == id) else {
            return;
        };
        let now = chrono::Utc::now();
        let mut clone = src.clone();
        clone.id = Uuid::new_v4();
        // The copied messages carry the transcripts along; each needs an id of
        // its own or two chats answer to one `chat://` prefix.
        clone.reid_children();
        clone.title = self
            .ui_locale()
            .tf("ui.chat.clone_suffix", &[("orig", &src.title)]);
        clone.created_at = now;
        clone.modified_at = now;
        let new_id = clone.id;
        if let Err(err) = self.storage.json().save_chat(&clone) {
            let _ = self.evt_tx.send(AppEvent::ChatListError(
                self.ui_locale()
                    .tf("ui.err.chat_clone_failed", &[("err", &err.to_string())]),
            ));
            return;
        }
        self.copy_attachment_indexes(id, &clone);
        self.chats.insert(0, clone);
        self.emit_chat_list();
        self.activate(new_id);
    }

    /// Copies the chat conversation — or the part `range` names — to the clipboard
    /// (spec §11.2): the orchestrator (the owner of `Chat`) builds the text and emits
    /// `CopyToClipboard`, or `CopyExcerpt` with the count for a part — writing to the
    /// clipboard and the confirmation are done by the UI layer (`runtime`). An empty
    /// chat → a clear error.
    pub(super) fn handle_copy_chat(
        &mut self,
        id: Uuid,
        range: crate::features::chat_export::CopyRange,
    ) {
        let Some(view) = self.view(id) else {
            return;
        };
        let (title, messages) = match view {
            super::ChatView::Top(chat) => (chat.title.clone(), chat.messages.clone()),
            super::ChatView::Child { run, .. } => (run.title.clone(), run.messages.clone()),
        };
        // Role labels come from the chat's profile (spec §5.1): a custom name replaces
        // the localized "User:"/"Assistant:"; a transcript's are the parent persona
        // and the sub-agent (see `names_of`).
        let names = self.names_of(id);
        match crate::features::chat_export::format_range(
            &title,
            &messages,
            range,
            &self.config.copy,
            &names,
            self.ui_locale(),
        ) {
            Some(copied) if range == crate::features::chat_export::CopyRange::All => {
                let _ = self.evt_tx.send(AppEvent::CopyToClipboard(copied.text));
            }
            Some(copied) => {
                let _ = self.evt_tx.send(AppEvent::CopyExcerpt {
                    text: copied.text,
                    messages: copied.messages,
                });
            }
            None => {
                let _ = self.evt_tx.send(AppEvent::ChatListError(
                    self.ui_locale().t("ui.err.nothing_to_copy").into(),
                ));
            }
        }
    }

    /// Writes a chat to a file (`/export`, docs/history/chat-export-file.md).
    ///
    /// The orchestrator finishes this one itself rather than handing content
    /// back to the UI: it owns `Chat`, it already does disk I/O, and the answer
    /// the user needs is a **path**. A relative path — or the generated name a
    /// bare `/export` gets — resolves against the process's current working
    /// directory (fork F3), which is where the user launched the app.
    pub(super) fn handle_export_chat(
        &mut self,
        id: Uuid,
        format: ExportFormat,
        path: Option<&str>,
    ) {
        let ui = self.ui_locale();
        // A transcript exports as the chat it looks like: a copy of its
        // messages under its own title, in its parent's profile — the point of
        // an export is a copy (docs/research/subagent-chats.md §3.6).
        let transcript: Option<crate::entities::chat::Chat> = match self.view(id) {
            Some(super::ChatView::Child { parent, run }) => {
                let mut chat = crate::entities::chat::Chat::from_profile(
                    &crate::entities::profile::Profile::new("", &run.system_message),
                    run.title.clone(),
                );
                chat.id = run.id;
                chat.profile_id = parent.profile_id;
                chat.created_at = run.created_at;
                chat.modified_at = run.finished_at.unwrap_or(run.created_at);
                chat.messages = run.messages.clone();
                Some(chat)
            }
            _ => None,
        };
        let Some(chat) = transcript
            .as_ref()
            .or_else(|| self.chats.iter().find(|c| c.id == id))
        else {
            return;
        };
        let content = match format {
            ExportFormat::Markdown => {
                let names = self.names_of(id);
                match crate::features::chat_export::format_conversation(
                    &chat.title,
                    &chat.messages,
                    &self.config.copy,
                    &names,
                    ui,
                ) {
                    Some(text) => text,
                    // The same refusal the clipboard gives for an empty chat:
                    // writing a file with nothing in it would be worse.
                    None => {
                        let _ = self
                            .evt_tx
                            .send(AppEvent::Error(ui.t("ui.err.nothing_to_copy").into()));
                        return;
                    }
                }
            }
            ExportFormat::Json => {
                // The format requires the chat's profile in the same file.
                let Some(profile) = self.profiles.iter().find(|p| p.id == chat.profile_id) else {
                    let _ = self
                        .evt_tx
                        .send(AppEvent::Error(ui.t("ui.export.err.no_profile").into()));
                    return;
                };
                let doc = crate::features::chat_export::to_import_json(chat, profile);
                match serde_json::to_string_pretty(&doc) {
                    Ok(text) => text,
                    Err(err) => {
                        let _ = self.evt_tx.send(AppEvent::Error(
                            ui.tf("ui.export.err.failed", &[("err", &err.to_string())]),
                        ));
                        return;
                    }
                }
            }
        };

        let target = match path {
            Some(p) => typed_path(p),
            None => PathBuf::from(crate::features::chat_export::export_filename(
                &chat.title,
                format.extension(),
                Utc::now(),
            )),
        };
        // Refuse an existing file (fork F5): overwriting somebody's export
        // silently is the kind of loss this project avoids everywhere else.
        if target.exists() {
            let _ = self.evt_tx.send(AppEvent::Error(
                ui.tf("ui.export.err.exists", &[("path", &display_path(&target))]),
            ));
            return;
        }
        if let Err(err) = std::fs::write(&target, content) {
            let _ = self.evt_tx.send(AppEvent::Error(ui.tf(
                "ui.export.err.write",
                &[("path", &display_path(&target)), ("err", &err.to_string())],
            )));
            return;
        }
        // The absolute path, because a relative one answers "where?" with the
        // question again — and finding the file is the whole point when the
        // terminal is on another machine.
        let note = match format {
            ExportFormat::Markdown => ui.tf("ui.export.done", &[("path", &display_path(&target))]),
            // Said on every JSON export, not buried in the docs: the format has
            // nowhere to put tool calls, and noticing that later is worse.
            ExportFormat::Json => ui.tf("ui.export.done_json", &[("path", &display_path(&target))]),
        };
        let _ = self.evt_tx.send(AppEvent::Notice(note));
    }

    pub(super) fn handle_delete(&mut self, id: Uuid) {
        if self.refuse_on_child(id) {
            return;
        }
        // Unconditional (not a setting): the chat being spoken is about to disappear.
        if self.active_id == Some(id) {
            self.stop_tts();
        }
        match self.storage.json().hide_chat(id) {
            Ok(false) => return,
            Err(err) => {
                let _ = self.evt_tx.send(AppEvent::ChatListError(
                    self.ui_locale()
                        .tf("ui.err.chat_delete_failed", &[("err", &err.to_string())]),
                ));
                return;
            }
            Ok(true) => {}
        }
        // A run out in the background for this chat has nowhere to land, and a
        // follow-up planned in it nowhere to return to.
        self.cancel_background_runs_of(id);
        self.cancel_followups_of(id);
        self.chats.retain(|c| c.id != id);
        self.saves.forget(id);
        // Staging is keyed by chat, so a deleted chat's slot has to go with it —
        // otherwise its images would be carried into whatever the screen shows next.
        self.forget_staged_images(id);
        // A hidden chat never appears in the list, so it must not appear in
        // content-search results either (see [`super::search`]).
        self.forget_chat_index(id);
        self.forget_attachment_indexes(&[id]);

        // If the active one was deleted — pick another (or create a new one).
        if self.active_id == Some(id) {
            self.active_id = None;
            if let Some(next) = self.chats.first().map(|c| c.id) {
                self.emit_chat_list();
                self.activate(next);
            } else {
                self.handle_new_chat(None);
            }
        } else {
            self.emit_chat_list();
        }
    }
}
