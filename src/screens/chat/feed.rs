//! Chat screen — projecting AppEvent into the feed (messages, generation, tool blocks, tokens). Part of the [`super`] module; split out of the
//! chat.rs monolith (see docs/history/refactoring-god-objects.md, stage 2).

use super::*;

// Imported here rather than through `super`: `screens` may not depend on `app`
// (FSD), so the landing comes from `entities`, where both layers can see it —
// the `LiveTurn` precedent.
use crate::entities::feed_landing::{FeedLanding, FeedPlace};
use crate::features::file_view::FileView;

impl ChatScreen {
    /// Marks that the feed content changed (streaming, a new message, a note,
    /// an edit): if the feed contains risk-group glyphs, the next frame is drawn as a **full
    /// redraw** — otherwise legacy terminals leave artifacts from changed
    /// emoji lines. See [`is_risky_glyph`], [`crate::shared::ui::prime_full_redraw`].
    ///
    /// Called by **mutators**, not by render fact: the artifact must not be shown even
    /// for a single frame. Detecting "there's a risk" from a render fact would lag a frame
    /// behind (a cache miss is only visible there), and the artifact would flash —
    /// hiding this behind synchronized output isn't possible, conhost ignores mode 2026.
    ///
    /// The risk flag is cached and **only accumulates**: edits always affect the
    /// last block, so we only check it, while a full feed rebuild
    /// ([`Self::activate_chat`]) recomputes it from scratch. Over-estimating is
    /// safe — an extra redraw isn't visible, a missed one leaves an artifact.
    pub(super) fn mark_feed_changed(&mut self) {
        if !self.feed_has_risky
            && let Some(last) = self.feed.last()
        {
            self.feed_has_risky = feed_msg_has_risky_glyph(last);
        }
        if self.feed_has_risky {
            self.full_redraw = true;
        }
    }

    /// Updates the chat title in the projection (after a manual/auto rename).
    /// Changes the title in the feed header if this is the active chat. The list and the
    /// overlay are additionally updated by the `ChatList` event (`set_chat_list`).
    pub fn rename_chat(&mut self, id: Uuid, title: String) {
        if self.active_chat == Some(id) {
            self.title = title.clone();
        }
        if let Some(c) = self.chats.iter_mut().find(|c| c.id == id) {
            c.title = title;
        }
    }

    /// Rebuilds the feed for a chat. `landing` — where the view stands once it
    /// is rebuilt ([`FeedLanding`], docs/research/feed-landing.md §3.2): the
    /// tail for an ordinary opening, the first row, a message to jump to with
    /// the query to highlight inside it, a message to show without moving the
    /// view, or a place read earlier. `feed_view` — the chat's stored collapse state
    /// ("thoughts"/tool calls, spec §11.3). `compaction` — the history-compaction
    /// boundary `(the id of the first message still sent verbatim, the rolling
    /// summary)`, or `None` when nothing is folded (spec §6.7).
    #[allow(clippy::too_many_arguments)]
    pub fn activate_chat(
        &mut self,
        id: Uuid,
        title: String,
        messages: &[Message],
        draft: &str,
        feed_view: FeedView,
        landing: FeedLanding,
        compaction: Option<(Uuid, String)>,
    ) {
        // Where the view's first row is, read while the feed it was drawn from
        // is still here: a rebuild of the open chat can put the view back on it
        // (research §3.3). Another chat's rows are not this one's.
        let same_chat = self.active_chat == Some(id);
        let held = same_chat.then(|| self.feed_place()).flatten();
        // A refresh: the chat that is open got rows by itself, and the feed is
        // rebuilt to show them. The person opened nothing, so what is theirs
        // stays — the view, the in-feed search, the selection, a jump's mark,
        // an open list, the input box (research §3.6). Everything below that
        // belongs to *arriving in* a chat is skipped for it.
        let refresh = same_chat && landing == FeedLanding::Hold;
        // The editing mode is the open chat's: another chat's activation ends
        // it first, the draft's box given back, so the draft loaded below
        // lands in the person's box (docs/research/message-edit.md §3.2).
        if !same_chat {
            self.close_edit();
        }
        // A jump's mark is a feed index, and a rebuild drops the feed's notes:
        // the message it is on is read here and found again below.
        let marked = refresh.then(|| self.feed_view.marked(&self.feed)).flatten();
        // A text shown for reading is nobody's stored message either, and the person
        // may be in the middle of it: a refresh puts it back.
        let viewed = if refresh {
            self.viewed_files()
        } else {
            Vec::new()
        };
        // Switching chats resets the generation state: "orphaned" chunks of the
        // previous generation must not land in the new chat's feed.
        self.active_chat = Some(id);
        self.title = title;
        self.current_gen = None;
        self.generating = false;
        self.live_turn = None;
        self.background_run = false;
        self.stream_role = FeedRole::Assistant;
        // Only a transcript can grow in place (see `grow_transcript`); a
        // chat's feed is rebuilt by activation alone.
        self.transcript = if self.child.is_some() {
            messages.to_vec()
        } else {
            Vec::new()
        };
        // The token counter belongs to the previous chat — clear it so it doesn't linger
        // in the status line after switching (the status bar hides the counter when
        // `tokens == 0 && context == None`). A refresh is the same chat's, and
        // the figure is still its last turn's.
        if !refresh {
            self.gen_tokens = 0;
            self.gen_context = None;
            self.gen_context_exact = false;
            self.gen_reasoning = 0;
            self.gen_cached = None;
        }
        // The collapse state belongs to the chat, so it is applied **before**
        // the feed is built: the block cache is keyed on it (spec §11.3). So is
        // the compaction boundary — both are per-chat rendering inputs.
        self.feed_view.set_view(feed_view);
        self.feed_view.set_compaction(compaction);
        // Which `chat://` references resolve depends on the profile, which the
        // new chat may have changed — a third per-chat rendering input, applied
        // before the feed is built for the same reason (spec §11.3).
        self.refresh_known_chats();
        if !refresh {
            // The reference picker lists the *previous* chat's links.
            self.chat_links = None;
            // So does a list of its messages or its branches.
            self.branch_popup = None;
            // A selection points into the previous chat's rows — and a block of
            // the new one that happens to match by fingerprint would keep it.
            // (Under a refresh the widget keeps a selection whose blocks it
            // did not rebuild, and drops one whose blocks moved.)
            self.feed_view.clear_selection();
            self.mouse_press = None;
        }
        // Stitch agentic-loop rounds into one "Assistant:" block with inline tool blocks.
        self.feed = FeedMessage::from_messages(messages);
        // A sub-agent transcript opens with its persona (spec §11.3) — the one
        // thing a reader of one wants first, and a chat never shows.
        if let Some(child) = &self.child {
            self.feed
                .insert(0, FeedMessage::system(child.system_message.clone()));
        }
        self.put_back(viewed);
        // The feed was replaced wholesale — recompute "is there a risk" from scratch (from
        // here on the flag only accumulates based on the last block).
        self.feed_has_risky = self.feed.iter().any(feed_msg_has_risky_glyph);
        self.mark_feed_changed();
        if refresh {
            self.feed_view.remark(&self.feed, marked);
            // A feed that follows its tail still does, and shows what arrived.
            // One that does not keeps the rows it shows: the place read before
            // the rebuild, since the notes that left took their rows with them.
            // A landing no frame has drawn yet is still owed, and is left.
            if !self.feed_view.is_following()
                && !self.feed_view.awaits_frame()
                && let Some(place) = held
            {
                self.feed_view.restore_place(&self.feed, place);
            }
            return;
        }
        // The anchor and the marker index a feed that no longer exists — drop
        // both, so neither can survive into the wrong chat. (The marker outlives
        // a manual scroll on purpose, so a chat switch is the one place that has
        // to clear it explicitly.)
        // The feed is renumbered under any in-feed search, and `Ctrl+E`/`Ctrl+R`/
        // a rewrite round/a cross-chat jump all arrive here (§1.5) — so close it
        // rather than leave it pointing at messages that moved.
        self.search = None;
        self.search_last.clear();
        self.feed_view.clear_search();
        self.feed_view.clear_focus();
        // Where the route that asked for this activation wants the view
        // (research §3.2). A message this feed doesn't show isn't found, so its
        // landing falls through to the tail (and `clear_focus` above already
        // dropped the previous highlight). See docs/history/chat-search-stage2.md §4.
        let landed = match landing {
            FeedLanding::Tail => false,
            FeedLanding::Top => {
                self.feed_view.scroll_to_top();
                true
            }
            FeedLanding::Jump { message, query } => {
                self.feed_view
                    .focus_message(&self.feed, message, Some(&query))
            }
            FeedLanding::Reveal { message } => {
                self.feed_view.reveal_message(&self.feed, message, held)
            }
            FeedLanding::Place(place) => self.feed_view.restore_place(&self.feed, place),
            // Another chat's: there is nothing of this one's to hold.
            FeedLanding::Hold => false,
        };
        if !landed {
            self.feed_view.scroll_to_bottom();
        }
        // The open chat rebuilt under the editing mode: the mark on the
        // message in the box was the old feed's (a refresh keeps it above).
        if let Some(message) = self.editing_message() {
            self.feed_view.mark_message(&self.feed, message);
        }
        // Load the chat's saved draft into the input box (empty for a new chat)
        // — **when the chat changes**. The box is where the open chat's draft is
        // written, and the stored copy is that text sent a tick earlier: loading
        // it back on a rebuild of the same chat adds nothing, and takes the
        // cursor to the end, empties the undo history and can overwrite a
        // keystroke that has not been sent yet (research §2.2, §3.6).
        // Do NOT mark `draft_dirty` — otherwise we'd immediately send it back via the same
        // `SetDraft`; trigger the spellcheck recheck directly instead.
        if !same_chat {
            self.input.set_text(draft);
            self.spell_dirty = true;
            self.last_edit = None;
        }
    }

    /// The view's first row as a place that can be found again after the feed
    /// is rebuilt, or after another conversation was open in between
    /// (research §3.4) — what the way back from a followed reference keeps.
    /// `None` before the first frame and where no stored message is at or
    /// below that row.
    pub fn feed_place(&self) -> Option<FeedPlace> {
        self.feed_view.place(&self.feed)
    }

    /// Updates the history-compaction boundary after a live compaction
    /// (`AppEvent::Compacted`) — `(the id of the first message still sent
    /// verbatim, the rolling summary)`; `None` clears it.
    ///
    /// A feed mutator like any other: the boundary changes the rendered lines,
    /// so a legacy terminal needs the same full-redraw insurance every other
    /// content change takes out (see [`Self::mark_feed_changed`]).
    pub fn set_compaction(&mut self, compaction: Option<(Uuid, String)>) {
        self.feed_view.set_compaction(compaction);
        self.mark_feed_changed();
    }

    /// Returns the text for the input box after deleting the last exchange. If the field
    /// isn't empty, the text is prepended to its start (existing input isn't lost),
    /// separated by a blank line: the restored message is a message of its own,
    /// not a continuation of what is being typed, so the halves must read as two
    /// paragraphs instead of fusing into one. See spec §11.7.
    pub fn restore_input(&mut self, text: String) {
        // The draft's box, wherever it is: in the editing mode, the one set
        // aside (docs/research/message-edit.md §3.3).
        let existing = self.draft_box().text();
        if existing.is_empty() {
            self.draft_box_mut().set_text(&text);
            self.mark_draft_changed();
            return;
        }
        let restored = text.trim_end();
        let combined = if restored.is_empty() {
            // Nothing to prepend — the draft stays exactly as it was typed.
            existing
        } else {
            // Exactly one blank line between the halves, whatever whitespace
            // either side brought with it.
            let draft = existing.trim_start_matches(['\n', '\r']);
            format!("{restored}\n\n{draft}")
        };
        self.draft_box_mut().set_text(&combined);
        self.mark_draft_changed();
    }

    /// The echo of a message with no stored one behind it — what a test of
    /// the feed pushes.
    #[cfg(test)]
    pub fn push_user_message(&mut self, text: String) {
        self.echo_user_message(text, None);
    }

    /// The echo of the message the person sent (`AppEvent::UserMessage`),
    /// carrying the stored message's id: the bubble is that message from its
    /// first frame, so a fork can be made at it without opening the chat again
    /// (docs/research/chat-branches.md §3.6).
    pub fn echo_user_message(&mut self, text: String, id: Option<Uuid>) {
        self.feed.push(FeedMessage {
            role: FeedRole::User,
            text,
            thoughts: String::new(),
            tools: Vec::new(),
            streaming: false,
            message_ids: id.into_iter().collect(),
            // A user message has no model behind it, in the feed or on disk.
            model: None,
            voice: None,
            edited: false,
            viewed: None,
        });
        self.mark_feed_changed();
        // User-initiated: you sent it, you want to see it (§4).
        self.feed_view.scroll_to_bottom();
    }

    /// `model` — the model this turn goes to (`AppEvent::GenerationStarted`),
    /// shown in the streaming bubble's header when `interface.show_model_name`
    /// is on. See spec §11.3.
    pub fn begin_generation(&mut self, generation_id: Uuid, model: Option<String>) {
        self.open_reply_bubble(generation_id, model);
        // User-initiated (you pressed send/regenerate): show the new reply (§4).
        self.feed_view.scroll_to_bottom();
    }

    /// A turn the app started on a notice (`AppEvent::GenerationStarted::woken`)
    /// — a background run's result, a follow-up come due. Nobody pressed
    /// anything, so its bubble arrives on its own: it scrolls into view only
    /// if the feed was following its tail (docs/research/feed-landing.md §3.6).
    pub fn begin_woken_generation(&mut self, generation_id: Uuid, model: Option<String>) {
        self.open_reply_bubble(generation_id, model);
        self.feed_view.scroll_to_bottom_if_following();
    }

    /// The bubble a new turn streams into; whether the view goes to it is the
    /// caller's — who asked for the turn decides.
    fn open_reply_bubble(&mut self, generation_id: Uuid, model: Option<String>) {
        self.begin_turn(generation_id, model);
        self.drop_standing_branch_note();
        self.feed.push(FeedMessage {
            role: FeedRole::Assistant,
            text: String::new(),
            thoughts: String::new(),
            tools: Vec::new(),
            streaming: true,
            message_ids: Vec::new(),
            model: self.gen_model.clone(),
            voice: None,
            edited: false,
            viewed: None,
        });
        self.mark_feed_changed();
    }

    /// `/continue` (spec §6.4): the turn resumes the last assistant reply, so
    /// the stream goes **into its bubble** — re-opened for streaming, moved
    /// past any notes that landed after it (the "reply was cut short" note now
    /// reads above the reply it described), appended with no separator. With
    /// no assistant bubble to resume (a tool-result tail whose round filed
    /// nothing visible), a fresh bubble opens as for any turn.
    pub fn begin_continuation(&mut self, generation_id: Uuid, model: Option<String>) {
        self.begin_turn(generation_id, model);
        if !self.resume_last_assistant_bubble() {
            self.feed.push(FeedMessage {
                role: FeedRole::Assistant,
                text: String::new(),
                thoughts: String::new(),
                tools: Vec::new(),
                streaming: true,
                message_ids: Vec::new(),
                model: self.gen_model.clone(),
                voice: None,
                edited: false,
                viewed: None,
            });
        }
        self.mark_feed_changed();
        // User-initiated (you typed the command): show the resumed reply (§4).
        self.feed_view.scroll_to_bottom();
    }

    /// Re-opens the last assistant bubble for streaming, moved past any notes
    /// that landed after it (the "cut short" note then reads above the reply
    /// it described). `false` — the feed holds no assistant bubble to resume.
    /// Shared by `/continue`'s two entry points: a fresh start
    /// ([`Self::begin_continuation`]) and a mid-turn rebuild (`set_live_turn`).
    pub(super) fn resume_last_assistant_bubble(&mut self) -> bool {
        match self
            .feed
            .iter()
            .rposition(|m| m.role == FeedRole::Assistant)
        {
            Some(idx) => {
                let mut bubble = self.feed.remove(idx);
                bubble.streaming = true;
                self.feed.push(bubble);
                true
            }
            None => false,
        }
    }

    /// The per-turn state both openings share; the bubble is the difference.
    fn begin_turn(&mut self, generation_id: Uuid, model: Option<String>) {
        self.current_gen = Some(generation_id);
        self.generating = true;
        self.stream_role = FeedRole::Assistant;
        self.gen_tokens = 0;
        self.gen_context = None;
        self.gen_context_exact = false;
        self.gen_reasoning = 0;
        self.gen_cached = None;
        self.gen_model = model;
        self.pending_text_sep = false;
        self.pending_thoughts_sep = false;
    }

    /// Appends a tool block to the current assistant message (live, during the turn).
    /// A tool call is about to run (`AppEvent::ToolCallStarted`, spec §11.3):
    /// its card goes into the bubble at once, marked *running*, and
    /// [`Self::push_tool_call`] with the same `call_id` completes it.
    pub fn push_tool_call_started(
        &mut self,
        generation_id: Uuid,
        call_id: String,
        name: String,
        arguments: String,
    ) {
        if self.current_gen != Some(generation_id) {
            return;
        }
        self.ensure_streaming_bubble();
        if let Some(last) = self.feed.last_mut() {
            let text_offset = last.text.len();
            last.tools.push(crate::widgets::message_feed::FeedToolCall {
                name,
                arguments,
                result: String::new(),
                text_offset,
                images: 0,
                call_id: Some(call_id),
                running: true,
                fold: None,
            });
            self.mark_feed_changed();
            self.feed_view.scroll_to_bottom_if_following();
        }
    }

    pub fn push_tool_call(
        &mut self,
        generation_id: Uuid,
        call_id: String,
        name: String,
        arguments: String,
        result: String,
        images: usize,
    ) {
        if self.current_gen == Some(generation_id)
            && let Some(last) = self.feed.last_mut()
        {
            // The card this call opened, if it did — completed in place, so
            // the result lands where the *running…* was.
            if let Some(card) = last
                .tools
                .iter_mut()
                .find(|t| t.running && t.call_id.as_deref() == Some(call_id.as_str()))
            {
                card.result = result;
                card.images = images;
                card.running = false;
            } else {
                // The call happened after response text had already accumulated — record the
                // position, so the tool block lands at the call site, not in the "header".
                let text_offset = last.text.len();
                last.tools.push(crate::widgets::message_feed::FeedToolCall {
                    name,
                    arguments,
                    result,
                    text_offset,
                    images,
                    call_id: Some(call_id),
                    running: false,
                    fold: None,
                });
            }
            // Separate the next round's text/thoughts with a separator (matching a reload).
            self.pending_text_sep = true;
            self.pending_thoughts_sep = true;
            self.mark_feed_changed();
            // Arrives on its own mid-turn — must not yank a reader away (§4).
            self.feed_view.scroll_to_bottom_if_following();
        }
    }

    /// The assistant wrote a message and is continuing with a second one (the
    /// `send_followup_message` tool): finish the current bubble and add a new
    /// streaming assistant bubble — the next round's text will go into it.
    /// This way the live feed matches a reload (`from_messages` doesn't merge a
    /// message with `new_bubble`). See spec §9.3.
    pub fn continue_assistant(&mut self, generation_id: Uuid) {
        if self.current_gen != Some(generation_id) {
            return;
        }
        if let Some(last) = self.feed.last_mut() {
            last.streaming = false;
        }
        self.pending_text_sep = false;
        self.pending_thoughts_sep = false;
        self.feed.push(FeedMessage {
            role: FeedRole::Assistant,
            text: String::new(),
            thoughts: String::new(),
            tools: Vec::new(),
            streaming: true,
            message_ids: Vec::new(),
            // Same turn, same model — and the same answer the second message's
            // own metadata will carry once it is stored.
            model: self.gen_model.clone(),
            voice: None,
            edited: false,
            viewed: None,
        });
        self.mark_feed_changed();
        // Arrives on its own (the model chose to write another message) — §4.
        self.feed_view.scroll_to_bottom_if_following();
    }

    /// The assistant decided to rewrite the current message (the
    /// `rewrite_current_message` tool): discard the current bubble's already-accumulated
    /// text/thoughts/calls — the rewritten reply will go into the same bubble. See spec §9.3.
    pub fn rewrite_assistant(&mut self, generation_id: Uuid) {
        if self.current_gen != Some(generation_id) {
            return;
        }
        if let Some(last) = self.feed.last_mut() {
            last.text.clear();
            last.thoughts.clear();
            last.tools.clear();
            last.streaming = true;
        }
        self.pending_text_sep = false;
        self.pending_thoughts_sep = false;
        self.mark_feed_changed();
        // Arrives on its own (the model chose to rewrite) — §4.
        self.feed_view.scroll_to_bottom_if_following();
    }

    /// Guarantees that `last` is a streaming assistant bubble (the target for chunks).
    /// If a note slipped into the feed mid-generation (e.g. an `AppEvent::Error`
    /// about hitting the round limit before the final synthesis), `last` ends up being
    /// a note — in that case open a new assistant bubble, otherwise the stream would go
    /// into the note and render as plain text with no markdown.
    fn ensure_streaming_bubble(&mut self) {
        let ok = matches!(
            self.feed.last(),
            Some(m) if m.role == self.stream_role && m.streaming
        );
        if !ok {
            self.feed.push(FeedMessage {
                role: self.stream_role,
                text: String::new(),
                thoughts: String::new(),
                tools: Vec::new(),
                streaming: true,
                message_ids: Vec::new(),
                model: self.gen_model.clone(),
                voice: None,
                edited: false,
                viewed: None,
            });
        }
    }

    /// The open dialogue transcript's next line (`AppEvent::TranscriptLine`,
    /// spec §9.13): the coming stream draws on `role`'s side. An empty
    /// streaming bubble is retargeted in place; otherwise the next chunk
    /// opens a bubble of that side.
    pub fn set_transcript_line(
        &mut self,
        generation_id: Uuid,
        role: crate::entities::message::MessageRole,
    ) {
        if self.current_gen != Some(generation_id) {
            return;
        }
        let role = match role {
            crate::entities::message::MessageRole::User => FeedRole::User,
            _ => FeedRole::Assistant,
        };
        self.set_stream_role(role);
    }

    /// Sets the current stream's side and retargets an empty streaming
    /// bubble in place (a bubble mid-content keeps its side; the next chunk
    /// after a role change opens a new one).
    pub(super) fn set_stream_role(&mut self, role: FeedRole) {
        self.stream_role = role;
        if let Some(last) = self.feed.last_mut()
            && last.streaming
            && last.role != role
            && last.text.is_empty()
            && last.thoughts.is_empty()
            && last.tools.is_empty()
        {
            last.role = role;
            self.mark_feed_changed();
        }
    }

    /// Shows the "retrying" chip, or clears it when a retry produced content.
    ///
    /// The chip is transient by construction: every path that ends the wait —
    /// content ([`Self::push_chunk`]/[`Self::push_thoughts`]) or the turn finishing
    /// ([`Self::finish_generation`]) — clears it, so it cannot outlive what it
    /// describes. Stale generations are dropped, as everywhere (spec §4.4).
    pub fn set_retrying(&mut self, generation_id: Uuid, attempt: u32, max: u32, delay_secs: u64) {
        if self.current_gen != Some(generation_id) {
            return;
        }
        self.retrying = Some(self.loc.tf(
            "ui.chat.bg.retry",
            &[
                ("attempt", &attempt.to_string()),
                ("max", &max.to_string()),
                ("secs", &delay_secs.to_string()),
            ],
        ));
    }

    /// Clears the retry chip: whatever it was waiting for has happened.
    fn clear_retrying(&mut self) {
        self.retrying = None;
    }

    /// The sub-agent chip (`AppEvent::SubagentProgress`, spec §9.3.2): worded
    /// here in the interface language; `None` clears it. Guarded by the
    /// generation id like every streaming event.
    pub fn set_subagent_progress(
        &mut self,
        generation_id: Uuid,
        run: Uuid,
        progress: Option<crate::entities::subagent::SubagentProgress>,
    ) {
        if self.current_gen != Some(generation_id) && self.live_turn != Some(generation_id) {
            return;
        }
        // One line per running run, keyed by its id: a report replaces the
        // run's line (and moves it last — the chip names the latest), its
        // `None` removes it. Several runs at once are the parallel group.
        self.subagents.retain(|(id, _)| *id != run);
        let Some(label) = progress.map(|p| {
            use crate::entities::subagent::RunProgressKind;
            let round = p.round.to_string();
            match p.kind {
                RunProgressKind::DialogueLine => self.loc.tf(
                    "ui.chat.bg.dialogue",
                    &[("name", &p.name), ("line", &round)],
                ),
                RunProgressKind::DialogueDirector => self
                    .loc
                    .tf("ui.chat.bg.dialogue_director", &[("name", &p.name)]),
                RunProgressKind::Subagent => match p.tool {
                    Some(tool) => self.loc.tf(
                        "ui.chat.bg.subagent_tool",
                        &[("name", &p.name), ("round", &round), ("tool", &tool)],
                    ),
                    None => self.loc.tf(
                        "ui.chat.bg.subagent",
                        &[("name", &p.name), ("round", &round)],
                    ),
                },
            }
        }) else {
            return;
        };
        self.subagents.push((run, label));
    }

    pub fn push_chunk(&mut self, generation_id: Uuid, text: &str) {
        if self.current_gen != Some(generation_id) {
            return;
        }
        self.clear_retrying();
        self.ensure_streaming_bubble();
        if let Some(last) = self.feed.last_mut() {
            // The round's first text after a tool call gets an empty-line
            // separator (matching `FeedMessage::from_messages`).
            if self.pending_text_sep {
                self.pending_text_sep = false;
                if !last.text.is_empty() {
                    last.text.push_str("\n\n");
                }
            }
            last.text.push_str(text);
        }
        self.mark_feed_changed();
    }

    pub fn push_thoughts(&mut self, generation_id: Uuid, text: &str) {
        if self.current_gen != Some(generation_id) {
            return;
        }
        self.clear_retrying();
        self.ensure_streaming_bubble();
        if let Some(last) = self.feed.last_mut() {
            if self.pending_thoughts_sep {
                self.pending_thoughts_sep = false;
                if !last.thoughts.is_empty() {
                    last.thoughts.push('\n');
                }
            }
            last.thoughts.push_str(text);
        }
        self.mark_feed_changed();
    }

    /// Updates the token counter of the current generation (live). Ignores stale
    /// events (by `generation_id`). Updates the context (the conversation) only when it's
    /// set (`Some`), remembering whether it's an exact number or an estimate — and the
    /// cache figure with it, which describes the same request.
    pub fn set_token_usage(
        &mut self,
        generation_id: Uuid,
        completion: u64,
        context: Option<u64>,
        context_exact: bool,
        reasoning: Option<u32>,
        cached: Option<u32>,
    ) {
        if self.current_gen == Some(generation_id) {
            self.gen_tokens = completion;
            if let Some(c) = context {
                self.gen_context = Some(c);
                self.gen_context_exact = context_exact;
                self.gen_cached = cached;
            }
            // Reasoning tokens are only known from `usage` (Some) — otherwise leave them be.
            if let Some(r) = reasoning {
                self.gen_reasoning = r;
            }
        }
    }

    /// The figures a finished turn leaves on the counter (spec §11.3) — drawn
    /// muted, as after any reply — for a frame that runs no turn: the
    /// screenshot of the showcase chat (`app/demo_shots.rs`).
    #[cfg(test)]
    pub(crate) fn show_finished_turn_usage(
        &mut self,
        completion: u64,
        context: u64,
        reasoning: u32,
        cached: Option<u32>,
    ) {
        self.gen_tokens = completion;
        self.gen_context = Some(context);
        self.gen_context_exact = true;
        self.gen_reasoning = reasoning;
        self.gen_cached = cached;
    }

    pub fn finish_generation(
        &mut self,
        generation_id: Uuid,
        reason: FinishReason,
        continuable: bool,
    ) {
        // A transcript view of the turn that just ended: the chip goes, the
        // feed is not the turn's (docs/subagent-live.md §3.4).
        if self.live_turn == Some(generation_id) && self.current_gen.is_none() {
            self.live_turn = None;
            self.subagents.clear();
            return;
        }
        if self.current_gen != Some(generation_id) {
            return;
        }
        // A transcript's own stream ending leaves the turn's chip guard alone:
        // the turn goes on, and its chip is cleared by its own events.
        if self.live_turn == Some(generation_id) {
            self.live_turn = None;
        }
        if let Some(last) = self.feed.last_mut() {
            last.streaming = false;
            // A card still running when the turn ended (cancelled, timed out
            // mid-call) must not say *running…* forever.
            for card in last.tools.iter_mut().filter(|t| t.running) {
                card.running = false;
            }
        }
        self.generating = false;
        self.current_gen = None;
        // The run's stream ended — whatever the outcome, the stop key stops
        // nothing now, so the footer must stop advertising it (spec §11.2).
        self.background_run = false;
        self.clear_retrying();
        self.subagents.clear();
        // The interruption notes name `/continue` only when it would actually
        // work (`continuable` — fork F9); `Length` gets a note at all only
        // since the command existed to make one actionable (spec §6.4). A
        // cancelled turn always answers; a length-cut reply used to stop
        // mid-sentence with nothing on screen saying why. So did a reply the
        // provider's content filter stopped, which is never continuable
        // (docs/research/content-filter-finish.md).
        let note = match (reason, continuable) {
            (FinishReason::Cancelled, true) => Some("ui.chat.gen_cancelled_continuable"),
            (FinishReason::Cancelled, false) => Some("ui.chat.gen_cancelled"),
            (FinishReason::Length, true) => Some("ui.err.reply_truncated_continuable"),
            (FinishReason::Length, false) => Some("ui.err.reply_truncated"),
            (FinishReason::Filtered, _) => Some("ui.err.reply_filtered"),
            _ => None,
        };
        if let Some(key) = note {
            self.push_note(self.loc.t(key));
        }
    }

    /// The turn's rows as they landed in the chat (`AppEvent::TurnLanded`): the
    /// bubbles that streamed the turn take the stored messages' ids and their
    /// cards' keys, so the reply just written folds by a click like one opened
    /// from the list (docs/research/block-fold-and-partial-copy.md §3.2).
    ///
    /// Paired from the end, by role, over the people's and the assistant's
    /// bubbles — the screen's own notes between them are skipped; the first
    /// pair whose roles differ ends it. A bubble whose cards do not match the
    /// stored ones in number is replaced by the stored projection whole: it is
    /// what opening the chat again would draw.
    pub fn key_landed_turn(&mut self, chat_id: Uuid, messages: &[Message]) {
        if self.active_chat != Some(chat_id) {
            return;
        }
        let spoken = |m: &FeedMessage| matches!(m.role, FeedRole::User | FeedRole::Assistant);
        let mut stored = FeedMessage::from_messages(messages)
            .into_iter()
            .filter(spoken)
            .rev();
        let mut changed = false;
        for item in self.feed.iter_mut().rev().filter(|m| spoken(m)) {
            let Some(landed) = stored.next() else {
                break;
            };
            if landed.role != item.role {
                break;
            }
            if item.tools.len() == landed.tools.len() {
                for (card, kept) in item.tools.iter_mut().zip(&landed.tools) {
                    card.fold = kept.fold;
                }
                item.message_ids = landed.message_ids;
            } else {
                *item = landed;
            }
            changed = true;
        }
        if changed {
            self.mark_feed_changed();
        }
    }

    /// The open conversation's branches (`AppEvent::Branches`, sent with every
    /// activation): what `/branch` lists and resolves against
    /// (docs/research/chat-branches.md §3.6–§3.7).
    ///
    /// A tail parked at the line's **end** has no bubble to carry a mark: the
    /// line stops on the message it continues from. That is the state a fork
    /// leaves until the person writes, so it is said in a note — derived from
    /// the branches, hence drawn again whenever the chat is opened in that
    /// state, and naming the command that returns.
    ///
    /// The branches are sent again whenever the line moved or grew, so the
    /// note is said **once where it stands**: one that already stands after
    /// the conversation's last message is not repeated. And it is not said
    /// **while a turn is being written here**: the line's end is about to
    /// move, and a note pushed under a streaming bubble would split the reply
    /// in two — the next chunk opens a bubble below whatever ends the feed.
    /// That is the chat re-opened in the middle of a regeneration, whose
    /// replaced reply is parked at the line's end until the new one lands.
    /// What the turn lands is followed by the branches again, and the note is
    /// said then if it is still true.
    pub fn set_branches(&mut self, view: BranchView) {
        self.branches = view;
        self.feed_view.set_variants(&self.branches.marks);
        self.mark_feed_changed();
        let at_end: Vec<&BranchInfo> = self.branches.parked.iter().filter(|b| b.at_end).collect();
        self.branch_note = match at_end.as_slice() {
            [] => None,
            [only] => Some(self.loc.tf(
                "ui.branch.note_one",
                &[
                    ("count", &only.bubbles.to_string()),
                    ("number", &only.number.to_string()),
                    ("variant", &only.variant.to_string()),
                ],
            )),
            many => Some(
                self.loc
                    .tf("ui.branch.note_many", &[("count", &many.len().to_string())]),
            ),
        };
        if let Some(text) = self.branch_note.clone()
            && !self.generating
            && self.standing_branch_note().is_none()
        {
            self.push_note(&text);
        }
    }

    /// Where the note [`Self::set_branches`] said for the branches as they
    /// are now stands, when it does: among the screen's own notes after the
    /// conversation's last message — an error or a notice said since may
    /// follow it.
    fn standing_branch_note(&self) -> Option<usize> {
        let text = self.branch_note.as_deref()?;
        self.feed
            .iter()
            .enumerate()
            .rev()
            .take_while(|(_, m)| {
                matches!(m.role, FeedRole::Note | FeedRole::File) && !m.is_numbered()
            })
            .find_map(|(at, m)| (m.text == text).then_some(at))
    }

    /// A turn that starts right under the note "what followed is kept as a
    /// branch" is writing that place's continuation: the reply it lands will
    /// carry the variants mark on its header, which says the same and returns
    /// to the branch by a click. So the note leaves — it would otherwise stand
    /// between a question and its new answer after every `Ctrl+R`
    /// (docs/research/chat-branches.md §3.10). A turn that lands nothing
    /// leaves the line where it was, and the branches sent after it say the
    /// note again.
    fn drop_standing_branch_note(&mut self) {
        if let Some(at) = self.standing_branch_note() {
            self.feed.remove(at);
        }
    }

    pub fn push_error(&mut self, message: &str) {
        let warn = self.palette.glyphs().warn;
        self.push_note(&format!("{warn} {message}"));
    }

    /// An answer to a command the person typed, which they have to read to go on — a
    /// list, a refusal: the feed goes to it. A note alone lands at the feed's end, and
    /// under a chapter open for reading that is hundreds of rows below the view
    /// (docs/lessons.md §4, *a note at the feed's end speaks only to a feed that stands
    /// at its end*).
    pub(super) fn push_answer(&mut self, text: &str) {
        self.push_note(text);
        self.feed_view.scroll_to_bottom();
    }

    /// [`Self::push_answer`] for a refusal.
    pub(super) fn push_refusal(&mut self, message: &str) {
        let warn = self.palette.glyphs().warn;
        self.push_answer(&format!("{warn} {message}"));
    }

    /// The feed's texts, oldest first — for the tests a layer up, which see the screen
    /// only through its public surface (the paste's routing, `app::runtime`).
    #[cfg(test)]
    pub(crate) fn feed_texts(&self) -> Vec<&str> {
        self.feed.iter().map(|m| m.text.as_str()).collect()
    }

    /// What the input box holds — the draft, or in the editing mode the
    /// message being edited — for a test outside the screen.
    #[cfg(test)]
    pub(crate) fn input_text(&self) -> String {
        self.input.text()
    }

    /// Appends a neutral note to the feed (e.g. a confirmation of a chat-list
    /// operation once the list screen is already closed — a late auto-title/copy reply).
    pub fn push_note(&mut self, text: &str) {
        self.feed.push(FeedMessage::note(text));
        self.mark_feed_changed();
        // Arrives on its own (an error, a late list-operation reply) — §4.
        self.feed_view.scroll_to_bottom_if_following();
    }

    /// Shows a text in the feed for reading (`/file view`, `/story view`;
    /// docs/research/file-view-and-story-text.md §3.1): a block of its own, the view on
    /// its first row. Showing the same thing again moves its block.
    ///
    /// It goes to the feed's end — or, while a reply is being written, above it: what
    /// lands under a streaming bubble splits the reply in two
    /// ([`Self::ensure_streaming_bubble`]).
    pub fn show_file(&mut self, view: FileView) {
        // The mark is a feed index, and blocks are about to move.
        let marked = self.feed_view.marked(&self.feed);
        self.feed
            .retain(|m| m.viewed.as_ref().is_none_or(|v| v.key != view.key));
        let item = FeedMessage::file(view);
        self.feed_has_risky |= feed_msg_has_risky_glyph(&item);
        let streaming = self
            .generating
            .then(|| self.feed.iter().rposition(|m| m.streaming))
            .flatten();
        let at = streaming.unwrap_or(self.feed.len());
        self.feed.insert(at, item);
        self.feed_view.remark(&self.feed, marked);
        self.mark_feed_changed();
        self.feed_view.show_block(at);
    }

    /// The texts shown for reading, each with the message it stands under.
    fn viewed_files(&self) -> Vec<(Option<Uuid>, FeedMessage)> {
        let mut under = None;
        let mut viewed = Vec::new();
        for item in &self.feed {
            if item.role == FeedRole::File {
                viewed.push((under, item.clone()));
            } else if let Some(&id) = item.message_ids.last() {
                under = Some(id);
            }
        }
        viewed
    }

    /// Puts them back into a rebuilt feed, each under its message — at the feed's end
    /// when that message has left it.
    fn put_back(&mut self, viewed: Vec<(Option<Uuid>, FeedMessage)>) {
        for (under, item) in viewed {
            let after = match under {
                None => 0,
                Some(id) => self
                    .feed
                    .iter()
                    .position(|m| m.message_ids.contains(&id))
                    .map_or(self.feed.len(), |at| at + 1),
            };
            let shown = self.feed[after..]
                .iter()
                .take_while(|m| m.role == FeedRole::File)
                .count();
            self.feed.insert(after + shown, item);
        }
    }

    /// The agentic loop is asking whether to run a dangerous tool call
    /// (spec §9.8). Opens the modal popup; the answer leaves as
    /// [`ChatIntent::ConfirmTool`].
    /// Opens the *Local servers* list over what answered
    /// (docs/research/local-servers.md, stage 2). An empty list is never sent.
    pub fn offer_local_servers(
        &mut self,
        offers: Vec<crate::shared::api::local_servers::LocalOffer>,
    ) {
        if !offers.is_empty() {
            self.local_servers = Some(LocalServerPickerState::new(offers));
        }
    }

    pub fn request_tool_confirm(
        &mut self,
        generation_id: Uuid,
        call_id: String,
        name: String,
        arguments: String,
        inputs: Option<crate::features::chat_inputs::ConfirmInputs>,
    ) {
        self.tool_confirm = Some(ToolConfirm {
            generation_id,
            call_id,
            name,
            arguments,
            inputs,
        });
    }
}

/// A character whose rendering on legacy terminals (conhost/Command Prompt) diverges
/// from `ratatui`'s model enough that changing the content leaves "hanging"
/// artifacts — halves of wide glyphs, pieces of the backdrop, drifted rows.
///
/// Risk classes (all about emoji, not CJK: terminals render width-2 ideographs
/// consistently, so there's no point triggering a full redraw over them):
/// - **VS16** (U+FE0F) — `🗂️`: `ratatui` sends this cluster's trailing cell
///   separately, see [`crate::shared::ui::prime_full_redraw`];
/// - **ZWJ** (U+200D) — `👨‍👩‍👧`: a composite cluster, the model's and the terminal's widths
///   diverge the most (a deliberate boundary, see the `shared/wrap.rs` doc);
/// - **skin-tone modifiers** (U+1F3FB..=U+1F3FF) — `👍🏽`;
/// - **supplementary-plane pictographs** (≥ U+1F000) — `😀`, `🔥`;
/// - **width-2 BMP emoji symbols** (`✅`, `⭐`, `✨`) — ordinary arrows/typography
///   from the same width-1 blocks don't fall into this.
pub(super) fn is_risky_glyph(c: char) -> bool {
    use crate::shared::wrap::char_width;
    matches!(c, '\u{FE0F}' | '\u{200D}')
        || ('\u{1F3FB}'..='\u{1F3FF}').contains(&c)
        || c >= '\u{1F000}'
        || (('\u{2190}'..='\u{2BFF}').contains(&c) && char_width(c) == 2)
}

/// Whether a feed item contains a risk-group glyph (in the text, "thoughts", or
/// tool-call arguments/result) — in that case a content change or
/// scroll requires a full redraw. See [`is_risky_glyph`].
pub(super) fn feed_msg_has_risky_glyph(m: &FeedMessage) -> bool {
    let has = |s: &str| s.chars().any(is_risky_glyph);
    has(&m.text) || has(&m.thoughts) || m.tools.iter().any(|t| has(&t.arguments) || has(&t.result))
}
