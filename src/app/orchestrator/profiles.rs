//! Managing profiles: creation, soft deletion with cascade, editing.

use uuid::Uuid;

use crate::app::events::AppEvent;
use crate::entities::profile::Profile;
use crate::features::profiles::ProfileEdit;
use crate::shared::config::ImpersonationProfile;

use super::Orchestrator;

impl Orchestrator {
    /// One-time migration of the legacy `Profile.impersonation_system_message` into a
    /// named impersonation profile (spec §11.8): for every profile that still carries a
    /// non-empty message and no reference, an impersonation profile "«name»
    /// (impersonation)" is created in `config.impersonation_profiles` and linked.
    ///
    /// Idempotent: a profile with a reference is skipped, so a repeat run (or an app
    /// downgrade/upgrade) doesn't duplicate anything. The legacy field itself is kept
    /// on disk — nothing reads it for prompt building any more.
    pub(super) fn migrate_impersonation_profiles(&mut self) {
        let loc = self.ui_locale();
        let mut created = Vec::new();
        let mut linked = Vec::new();
        for profile in &mut self.profiles {
            let legacy = profile.impersonation_system_message.trim();
            if legacy.is_empty() || profile.impersonation_profile_id.is_some() {
                continue;
            }
            let imp = ImpersonationProfile::new(
                loc.tf(
                    "ui.settings.imp_profile_migrated_name",
                    &[("name", &profile.name)],
                ),
                legacy,
            );
            profile.impersonation_profile_id = Some(imp.id);
            created.push(imp);
            linked.push(profile.clone());
        }
        if created.is_empty() {
            return;
        }
        let count = created.len();
        self.config.impersonation_profiles.extend(created);
        // The config first: a reference persisted without its target would dangle.
        // On failure the in-memory state stays consistent and the next launch retries.
        if let Err(err) = self.storage.json().save_config(&self.config) {
            tracing::warn!(error = %err, "failed to save migrated impersonation profiles");
            return;
        }
        for profile in &linked {
            if let Err(err) = self.storage.json().upsert_profile(profile) {
                tracing::warn!(error = %err, profile = %profile.id,
                    "failed to link the migrated impersonation profile");
            }
        }
        tracing::info!(count, "migrated legacy impersonation system messages");
    }

    /// Creates a new profile (validates the name), saves it, and refreshes the list.
    pub(super) fn handle_create_profile(&mut self, name: String, system_message: String) {
        let Some(mut profile) = crate::features::profiles::create(&name, system_message) else {
            let _ = self.evt_tx.send(AppEvent::Error(
                self.ui_locale().t("ui.err.profile_name_empty").into(),
            ));
            return;
        };
        // A new profile is created in the default scaffold language (defaults.json); while
        // it has no data yet, the language can be changed in settings. See docs/history/i18n.md.
        profile.language = self.default_language;
        if let Err(err) = self.storage.json().upsert_profile(&profile) {
            let _ = self.evt_tx.send(AppEvent::Error(
                self.ui_locale()
                    .tf("ui.err.profile_create_failed", &[("err", &err.to_string())]),
            ));
            return;
        }
        // Report the outcome: from the settings screen the new row is the
        // answer, but `/profile new` is typed in a chat where the profile list
        // is not on screen at all, and a command that appears to do nothing
        // reads as a refusal (docs/lessons.md §4). Emitted by the owner of the
        // data rather than by the command, so the claim is only made when the
        // write actually succeeded — and so both routes answer alike.
        let _ = self.evt_tx.send(AppEvent::Notice(
            self.ui_locale()
                .tf("ui.profile.created", &[("name", &name)]),
        ));
        self.profiles.push(profile);
        self.emit_profile_list();
        // The settings screen keeps its own copy of the profile list (from the
        // `Settings` snapshot), so without this re-emit a freshly created profile
        // would be invisible there until a restart — impossible to select, let alone
        // edit. The screen also auto-selects the newly appeared profile.
        self.emit_settings();
    }

    /// Forks the active conversation's profile (`/profile fork`, spec §10;
    /// docs/research/companion-platform.md C8 (a)): a new profile with every
    /// setting and the whole memory — copied by the store in one savepoint —
    /// and none of the chats. The profile is written first and taken back if
    /// the copy fails, so a fork is either whole or not there.
    pub(super) fn handle_fork_profile(&mut self, name: Option<String>) {
        let loc = self.ui_locale();
        let Some(source) = self
            .active_profile_id()
            .and_then(|pid| self.profiles.iter().find(|p| p.id == pid))
            .cloned()
        else {
            let _ = self
                .evt_tx
                .send(AppEvent::Notice(loc.t("ui.profile.fork_none").into()));
            return;
        };
        let name =
            name.unwrap_or_else(|| loc.tf("ui.profile.fork_name", &[("name", &source.name)]));
        let version = self
            .storage
            .db()
            .self_model_get(source.id)
            .ok()
            .flatten()
            .map(|m| m.version);
        let Some(fork) =
            crate::features::profiles::fork(&source, &name, chrono::Utc::now(), version)
        else {
            let _ = self
                .evt_tx
                .send(AppEvent::Error(loc.t("ui.err.profile_name_empty").into()));
            return;
        };
        let failed =
            |err: String| AppEvent::Error(loc.tf("ui.err.profile_fork_failed", &[("err", &err)]));
        if let Err(err) = self.storage.json().upsert_profile(&fork) {
            let _ = self.evt_tx.send(failed(err.to_string()));
            return;
        }
        let copied = match self.storage.db().profile_fork_copy(source.id, fork.id) {
            Ok(copied) => copied,
            Err(err) => {
                // Take the profile back: the copy left nothing in the store.
                let json = self.storage.json();
                if let Ok(mut all) = json.load_profiles() {
                    all.retain(|p| p.id != fork.id);
                    let _ = json.save_profiles(&all);
                }
                let _ = self.evt_tx.send(failed(format!("{err:#}")));
                return;
            }
        };
        tracing::info!(
            from = %source.id,
            to = %fork.id,
            notes = copied.notes,
            links = copied.links,
            sources = copied.knowledge_sources,
            chunks = copied.knowledge_chunks,
            versions = copied.self_model_versions,
            "profile forked"
        );
        let _ = self.evt_tx.send(AppEvent::Notice(loc.tf(
            "ui.profile.forked",
            &[
                ("fork", &fork.name),
                ("name", &source.name),
                ("notes", &copied.notes.to_string()),
                ("sources", &copied.knowledge_sources.to_string()),
                ("versions", &copied.self_model_versions.to_string()),
            ],
        )));
        self.profiles.push(fork);
        self.emit_profile_list();
        self.emit_settings();
    }

    /// Soft-deletes a profile with a cascade: its chats are hidden, and notes/RAG
    /// become unreachable (the profile is hidden). See spec §10, §12.3.
    pub(super) fn handle_delete_profile(&mut self, id: Uuid) {
        // Can't delete the last profile — otherwise there's nothing to create chats from.
        if self.profiles.len() <= 1 {
            let _ = self.evt_tx.send(AppEvent::Error(
                self.ui_locale().t("ui.err.profile_delete_last").into(),
            ));
            return;
        }
        // Read the name before the row goes, for the notice below.
        let name = self
            .profiles
            .iter()
            .find(|p| p.id == id)
            .map(|p| p.name.clone())
            .unwrap_or_default();
        match self.storage.hide_profile_cascade(id) {
            Ok(false) => return,
            Err(err) => {
                let _ = self.evt_tx.send(AppEvent::Error(
                    self.ui_locale()
                        .tf("ui.err.profile_delete_failed", &[("err", &err.to_string())]),
                ));
                return;
            }
            Ok(true) => {}
        }
        // Same reasoning as in `handle_create_profile`: the owner reports it, so
        // the typed route (`/profile delete`) is answered and the key route says
        // the same thing.
        let _ = self.evt_tx.send(AppEvent::Notice(
            self.ui_locale()
                .tf("ui.profile.deleted", &[("name", &name)]),
        ));
        self.profiles.retain(|p| p.id != id);
        // Its bot stops with it, and its token is not kept for nobody.
        self.refresh_bridges();
        let token = crate::shared::secrets::SecretKey::BridgeToken(id).storage_name();
        if crate::shared::secrets::stored_key(&self.config.api_keys, &token).is_some() {
            self.store_secret(&token, "");
        }
        // Remove the deleted profile's chats from memory.
        let removed: Vec<Uuid> = self
            .chats
            .iter()
            .filter(|c| c.profile_id == id)
            .map(|c| c.id)
            .collect();
        self.chats.retain(|c| c.profile_id != id);
        for cid in &removed {
            self.saves.forget(*cid);
            let _ = self.storage.db().followups_cancel_in_chat(*cid, None);
            // The cascade hid these chats — drop them from the content-search
            // index too (same rule as `handle_delete`, see [`super::search`]).
            self.forget_chat_index(*cid);
        }
        self.forget_attachment_indexes(&removed);
        self.emit_profile_list();
        // Same as in `handle_create_profile`: refresh the settings screen's copy,
        // otherwise it would keep showing (and editing) a deleted profile.
        self.emit_settings();
        self.refresh_followups();

        // If the active chat belonged to the deleted profile — switch away.
        let active_removed = self.active_id.is_some_and(|a| removed.contains(&a));
        if active_removed {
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

    /// Applies profile edits. A chat holds its own copy of the system message
    /// (spec §10): a begun chat keeps it, a pristine one still holding the old
    /// text follows the edit. Saves and re-emits the profile list/settings.
    pub(super) fn handle_update_profile(&mut self, id: Uuid, mut edit: ProfileEdit) {
        // A profile's voice may be what a spoken reply failed on (spec §11.9).
        self.auto_speech_failed = false;
        // The authoritative gate for changing the scaffold language (axis A, docs/history/i18n.md): if the profile
        // already has data, an actual language change is rejected (a safety net on top
        // of the UI's field lock). The language edit is dropped in that case, the rest are applied.
        if let Some(new_lang) = edit.language {
            let current = self
                .profiles
                .iter()
                .find(|p| p.id == id)
                .map(|p| p.language);
            if current == Some(new_lang) {
                edit.language = None; // the language isn't changing — the gate doesn't apply
            } else if self.profile_has_data(id) {
                edit.language = None;
                let _ = self.evt_tx.send(AppEvent::Error(
                    self.ui_locale().t("ui.err.profile_language_locked").into(),
                ));
            }
        }
        // The language the switch leaves behind, when one survived the gate —
        // `apply_edit` consumes the edit, and the re-derivation below compares
        // against the *old* locale's defaults.
        let old_lang = edit
            .language
            .and_then(|_| self.profiles.iter().find(|p| p.id == id))
            .map(|p| p.language);
        let Some(profile) = self.profiles.iter_mut().find(|p| p.id == id) else {
            return;
        };
        // The text the profile's untouched chats still hold — what an edit,
        // or a language switch re-seeding the default, moves them off.
        let old_system = profile.default_system_message.clone();
        if !crate::features::profiles::apply_edit(profile, edit) {
            let _ = self.evt_tx.send(AppEvent::Error(
                self.ui_locale().t("ui.err.profile_name_empty").into(),
            ));
            return;
        }
        // A data-free profile just switched scaffold language: untouched
        // localized defaults follow it — on the profile here, on its pristine
        // chats below (after the save settles the profile's final shape).
        if let Some(old) = old_lang {
            crate::features::profiles::reseed_language_defaults(profile, old);
        }
        let profile = profile.clone();
        if let Err(err) = self.storage.json().upsert_profile(&profile) {
            let _ = self.evt_tx.send(AppEvent::Error(
                self.ui_locale()
                    .tf("ui.err.profile_save_failed", &[("err", &err.to_string())]),
            ));
            return;
        }
        if let Some(old) = old_lang {
            self.rederive_pristine_chats(&profile, old);
        }
        self.follow_profile_system_message(&profile, &old_system);
        self.emit_profile_list();
        self.emit_settings();
        // Role names live on the profile and are resolved at render time — refresh
        // the feed's copy so a rename applies to the open chat immediately (spec §11.3).
        self.emit_character_names();
        // The follow-ups' switch, quiet hours and cap may have moved the next
        // delivery — or released one that is overdue (spec §9.3.6).
        self.tick_followups();
        self.emit_task_list();
        // The bridge's switch may have started or stopped the profile's bot.
        self.refresh_bridges();
    }

    /// Carries a changed profile system message into the profile's chats not
    /// yet begun (spec §10): a pristine chat holding the profile's previous
    /// text takes the new one, as if it were created now. That is the chat a
    /// first launch opens, and the one a person goes back to after writing a
    /// persona in the settings — before this, it kept the text it was created
    /// with and its first reply ignored the persona.
    ///
    /// A chat with conversation content keeps its copy (`/system` edits it);
    /// so does a pristine chat whose copy differs from the old text — `/system`
    /// set it, and the person's own text outranks the profile's. This is also
    /// the system-message half of a language switch: re-seeding the default
    /// moves the profile's text, and this follows it.
    fn follow_profile_system_message(&mut self, profile: &Profile, old: &str) {
        if profile.default_system_message == old {
            return;
        }
        let mut dirty: Vec<Uuid> = Vec::new();
        for chat in self
            .chats
            .iter_mut()
            .filter(|c| c.profile_id == profile.id && c.is_pristine() && c.system_message == old)
        {
            chat.system_message = profile.default_system_message.clone();
            dirty.push(chat.id);
        }
        for id in dirty {
            self.mark_dirty(id);
        }
    }

    /// Re-derives the localized defaults of the profile's pristine chats after
    /// a scaffold-language switch (axis A, spec §10): an untouched default
    /// title follows the new locale, and the role names are re-copied from the
    /// updated profile — as if the chat were created now (the system message
    /// follows in [`Self::follow_profile_system_message`], which every edit
    /// runs). Nothing else is touched (draft, attachments, workspace, sampling
    /// stay the user's). Chats with conversation content never get here — they
    /// lock the language (`profile_has_data`); a manually renamed title is kept.
    fn rederive_pristine_chats(&mut self, profile: &Profile, old_lang: crate::shared::i18n::Lang) {
        let old_title = crate::shared::i18n::locale(old_lang).t("defaults.chat_title");
        let new_title = crate::shared::i18n::locale(profile.language).t("defaults.chat_title");
        let mut dirty: Vec<Uuid> = Vec::new();
        let mut renamed: Vec<(Uuid, String)> = Vec::new();
        for chat in self
            .chats
            .iter_mut()
            .filter(|c| c.profile_id == profile.id && c.is_pristine())
        {
            if !chat.renamed_manually && chat.title == old_title {
                chat.title = new_title.to_string();
                renamed.push((chat.id, chat.title.clone()));
            }
            chat.character_names = profile.character_names.clone();
            dirty.push(chat.id);
        }
        if dirty.is_empty() {
            return;
        }
        for id in dirty {
            self.mark_dirty(id);
        }
        // The same pair a manual rename sends: the list redraws its rows, the
        // open chat's feed header updates without a rebuild (spec §11.2).
        self.emit_chat_list();
        for (id, title) in renamed {
            let _ = self.evt_tx.send(AppEvent::ChatRenamed { id, title });
        }
    }
}
