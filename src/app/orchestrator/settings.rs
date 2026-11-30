//! Application configuration and (re)launching the inference/embedding servers through
//! [`crate::app::supervisor::ServerSupervisor`]. The orchestrator is the sole writer of
//! `settings.json`.

use crate::app::events::AppEvent;
use crate::shared::config::{AppConfig, CloudProvider, ImpersonationMode, ServerMode};
use crate::shared::secrets::{ExternalSlot, SecretKey};
use crate::shared::server::ServerStatus;

use super::Orchestrator;
use super::engines::Server;

impl Orchestrator {
    /// Applies configuration edits: saves, restarts the server/registry if
    /// needed, and re-emits the settings. The sole writer of `settings.json`.
    pub(super) fn handle_update_config(&mut self, config: AppConfig) {
        let old = std::mem::replace(&mut self.config, config);
        // The speech settings may be what a spoken reply failed on: the next
        // failure is news again (spec §11.9).
        self.auto_speech_failed = false;
        // The "last-open chat" is an orchestrator property, not a value editable on
        // the settings screen. The config snapshot from the UI may carry a stale
        // value (e.g. `None` from startup) — restore the actual one, so an edit to
        // settings doesn't erase the memory of the chat.
        self.config.last_active_chat = old.last_active_chat;
        // Stored API keys are also an orchestrator property (`handle_set_api_key`):
        // the settings screen sends the key itself as a separate command, and the config
        // snapshot never carries them. Without restoring it, editing any setting would wipe the keys.
        self.config.api_keys = old.api_keys.clone();
        // MCP catalog TOFU pins are also an orchestrator property (`persist_mcp_pin`),
        // not editable in the UI: inherit by server id when the UI snapshot doesn't
        // carry them (a stale copy) — editing settings doesn't reset trust or
        // trigger a false `config.mcp` diff (an extra server restart).
        for srv in &mut self.config.mcp.servers {
            if srv.pinned_catalog.is_none()
                && let Some(prev) = old.mcp.servers.iter().find(|s| s.id == srv.id)
            {
                srv.pinned_catalog = prev.pinned_catalog.clone();
            }
        }
        if let Err(err) = self.storage.json().save_config(&self.config) {
            let _ = self.evt_tx.send(AppEvent::Error(
                self.ui_locale()
                    .tf("ui.err.save_settings_failed", &[("err", &err.to_string())]),
            ));
            self.config = old; // roll back to the previous state
            return;
        }
        // The bots' server may have changed (ADR 0013), or how they prepare a
        // picture; a bot whose start is as it was runs on undisturbed. Read
        // only once the stored keys are back and the file is saved: the screen's snapshot holds
        // none, and a bot read without its token is a bot stopped.
        if old.bridge != self.config.bridge || old.images != self.config.images {
            self.refresh_bridges();
        }
        // What the bots hear a voice note with (ADR 0013, stage C) — its key
        // among the stored ones, for the same reason.
        self.refresh_hearing();
        // A chat-server settings change (model/mode/port/…) — a restart (spec
        // §11.6), but deferred: the settings screen applies an edit on every field's
        // commit, and the debounce coalesces a series of quick edits into one restart
        // ([`super::restart_queue::RestartQueue`], flushed at the deadline in the loop).
        if self.config.engine != old.engine {
            self.restarts.mark_chat();
            // A mode change alters the set of available sampling parameters
            // (get_sampling/set_sampling) — rebuild the registry for the new
            // provider right away (cheap, in-memory; the schema needs to be
            // current starting from the very next turn).
            if self.config.engine.mode.cloud_provider() != old.engine.mode.cloud_provider() {
                self.rebuild_registry();
            }
        }
        // An impersonation-server settings change — a deferred reconnect.
        if self.config.impersonation_engine != old.impersonation_engine {
            self.restarts.mark_impersonation();
        }
        // An embedding-server settings change — a deferred reconnect.
        if self.config.embed != old.embed {
            self.restarts.mark_embed();
        }
        // What is provider-wide about the gateway reaches every slot that speaks
        // to it — and no other: `flush_restarts` compares it per slot, so a
        // managed server is not reloaded over a header it never sends.
        if self.config.openrouter != old.openrouter {
            let gateway = Some(CloudProvider::OpenRouter);
            if self.config.engine.mode.cloud_provider() == gateway {
                self.restarts.mark_chat();
            }
            if self.config.impersonation_engine.mode.cloud_provider() == gateway {
                self.restarts.mark_impersonation();
            }
            if self.config.embed.mode.cloud_provider() == gateway {
                self.restarts.mark_embed();
            }
        }
        // An MCP-servers settings change — a deferred re-raise (a debounce, like
        // the engines): killing/spawning processes is an expensive operation.
        if self.config.mcp != old.mcp {
            self.restarts.mark_mcp();
        }
        // A tool-parameter change — a registry rebuild (python_path, limits).
        // Video settings feed the same registry (the `youtube_watch` client is
        // built there), so they rebuild it too — and so does the gateway's
        // switch, which the gateway's video client is built with.
        if self.config.tools != old.tools
            || self.config.video != old.video
            || self.video_follows(&old.openrouter)
            // The picture slot's client and limits live in the registry too.
            || self.config.image_gen != old.image_gen
            || self.config.images != old.images
            || (self.config.image_gen.provider == crate::shared::config::ImageGenProvider::OpenRouter
                && self.config.openrouter != old.openrouter)
        {
            self.rebuild_registry();
            // The cap on background runs applies to the next start.
            self.background_slots
                .set_max(self.config.tools.subagent_background_max);
        }
        self.emit_settings();
    }

    /// Whether the video client was built with something of the gateway's that
    /// has changed since: the slot speaks to the gateway, and the provider-wide
    /// settings are not what they were.
    fn video_follows(&self, before: &crate::shared::config::OpenRouterSettings) -> bool {
        self.config.video.provider == crate::shared::config::VideoProvider::OpenRouter
            && self.config.openrouter != *before
    }

    /// Stores a secret entered in settings: encrypts it with the machine key
    /// (`shared::secrets`) and puts it into `config.api_keys` as **this** machine's
    /// entry. An empty value means removal. What has to happen afterwards depends
    /// on the kind of secret, which is why the command carries a typed
    /// [`SecretKey`] rather than a storage name.
    ///
    /// The plaintext lives only in the argument and in the consumer (the HTTP
    /// client, the archive, the MCP child process): what goes to disk is the
    /// ciphertext, and the UI's config snapshot doesn't carry secrets at all (only
    /// a "configured" flag). See docs/research/api-key-storage.md.
    pub(super) fn handle_set_secret(&mut self, key: SecretKey, value: String) {
        if !self.store_secret(&key.storage_name(), &value) {
            return;
        }
        match key {
            SecretKey::Provider(provider) => {
                // Re-raise only the servers whose active provider had its key changed
                // (the same debounce as for engine edits — see `flush_restarts`).
                let p = Some(provider);
                if self.config.engine.mode.cloud_provider() == p {
                    self.restarts.mark_chat();
                }
                if self.config.impersonation_engine.mode.cloud_provider() == p {
                    self.restarts.mark_impersonation();
                }
                if self.config.embed.mode.cloud_provider() == p {
                    self.restarts.mark_embed();
                }
                // The video slot reads a provider's key too — Gemini's, or the
                // gateway's — and its client lives in the tool registry, so a
                // change of that key has to rebuild it (cheap, in-memory), or
                // `youtube_watch` would keep reporting itself unconfigured until
                // the next unrelated settings edit.
                // So does the picture slot (`image_generate`, spec §9.15).
                if provider == self.config.video.provider.cloud_provider()
                    || provider == self.config.image_gen.provider.cloud_provider()
                {
                    self.rebuild_registry();
                }
            }
            // An external slot addresses exactly one server, so exactly one is
            // re-raised — no mode check is needed (unlike a provider key, which
            // several slots may or may not be pointing at). Speech is built per
            // utterance from a settings snapshot, so like the backup password it has
            // nothing to restart. See docs/history/external-api-key.md §5.4.
            SecretKey::External(slot) => match slot {
                ExternalSlot::Chat => self.restarts.mark_chat(),
                ExternalSlot::Impersonation => self.restarts.mark_impersonation(),
                ExternalSlot::Embed => self.restarts.mark_embed(),
                // Read for each voice note, from the settings as they stand.
                ExternalSlot::Tts | ExternalSlot::Stt => {}
            },
            // The value is handed to a child process at spawn time, so it only
            // takes effect on a re-apply — deferred like an engine edit. The
            // config itself is unchanged, so `McpManager::is_current` has to
            // compare the *resolved* environment, not just the settings (§9.1).
            SecretKey::McpEnv { .. } => self.restarts.mark_mcp(),
            // `WebSearch` takes its keyed backends at construction, so the key
            // only reaches the tool through a registry rebuild — the same
            // reason the Gemini branch above rebuilds for the video slot.
            // Cheap and in-memory; without it `web_search` would keep using the
            // keyless chain until the next unrelated settings edit.
            SecretKey::Search(_) => self.rebuild_registry(),
            // Read at backup/restore time, or when a notification is sent —
            // nothing to restart.
            SecretKey::BackupPassword | SecretKey::NtfyToken => {}
            // A profile's bot is started again with its new token, or
            // stopped when the token was cleared (ADR 0013).
            SecretKey::BridgeToken(_) => self.refresh_bridges(),
        }
        // A provider's key or the recognition slot's own may be what a voice
        // note is heard with.
        self.refresh_hearing();
        self.emit_settings();
    }

    /// Encrypts a secret into this machine's entry and persists the config.
    /// `false` — it failed and the error was already reported to the user; the
    /// previous state is restored, so a failed save never half-applies.
    pub(super) fn store_secret(&mut self, name: &str, value: &str) -> bool {
        let old = self.config.api_keys.clone();
        let label = || {
            format!(
                "{} · {}",
                crate::shared::secrets::machine_label(),
                chrono::Local::now().format("%Y-%m-%d")
            )
        };
        if let Err(err) =
            crate::shared::secrets::put_key(&mut self.config.api_keys, name, value.trim(), label)
        {
            let _ = self.evt_tx.send(AppEvent::Error(
                self.ui_locale()
                    .tf("ui.err.api_key_save_failed", &[("err", &err.to_string())]),
            ));
            return false;
        }
        if let Err(err) = self.storage.json().save_config(&self.config) {
            let _ = self.evt_tx.send(AppEvent::Error(
                self.ui_locale()
                    .tf("ui.err.save_settings_failed", &[("err", &err.to_string())]),
            ));
            self.config.api_keys = old; // roll back to the previous state
            return false;
        }
        true
    }

    /// Applies (re)launches of servers that were deferred by the debounce (the deadline expired):
    /// one `apply_*` per flagged server, and one shared status
    /// snapshot. Reads the **final** `self.config` — the config is already replaced during
    /// the edit, so a series of edits produces one restart with the final values.
    pub(super) fn flush_restarts(&mut self) {
        let (chat, embed, imp, mcp) = self.restarts.take();
        let loc = self.ui_locale();
        let keys = &self.config.api_keys;
        let gateway = &self.config.openrouter;
        // The flag only says "something was edited"; whether a restart is *worth doing*
        // is decided here, against what each server is actually running. An edit and its
        // undo (`Ctrl+Z`) both raise the flag, and the final config then equals the
        // applied one — restarting would reload the server with the values it already
        // has, and for a managed one that means killing and reloading a GGUF for
        // nothing. See docs/history/settings-undo.md §5.1.
        let mut applied_any = false;
        let chat_applied = chat
            && !self
                .engines
                .chat_is_current(&self.config.engine, keys, gateway);
        if chat_applied {
            self.engines
                .apply_chat(&self.config.engine, keys, gateway, loc);
            applied_any = true;
        }
        if embed
            && !self
                .engines
                .embed_is_current(&self.config.embed, keys, gateway)
        {
            let dress = self.embedder_dress();
            self.engines
                .apply_embed(&self.config.embed, keys, gateway, loc, dress);
            applied_any = true;
        }
        if imp
            && !self.engines.impersonation_is_current(
                &self.config.impersonation_engine,
                keys,
                gateway,
            )
        {
            self.engines
                .apply_impersonation(&self.config.impersonation_engine, keys, gateway, loc);
            applied_any = true;
        }
        // Decided while `keys` is still borrowed; what follows takes `self` whole.
        let mcp_stale = mcp && !self.mcp.is_current(&self.config.mcp, keys);
        if chat_applied {
            self.refresh_chat_engine();
        }
        if mcp_stale {
            self.apply_mcp_settings();
        }
        if applied_any {
            self.emit_server_status();
        }
    }

    /// (Re-)raises the chat server from `config.engine` and emits a status snapshot.
    /// The immediate startup path (before the `run` loop); settings edits
    /// go through the `restarts` debounce queue → [`Self::flush_restarts`].
    pub(super) fn apply_chat_settings(&mut self) {
        let loc = self.ui_locale();
        self.engines.apply_chat(
            &self.config.engine,
            &self.config.api_keys,
            &self.config.openrouter,
            loc,
        );
        self.refresh_chat_engine();
        self.emit_server_status();
    }

    /// Everything that was learned from the chat engine is asked again: it has
    /// just been replaced.
    ///
    /// Called by **every** path that applies one — the start-up and the settings
    /// edit alike. Until the second one did, what was learned survived any
    /// switch that flipped no status: a managed or external server announces
    /// itself through its probe, which lands here by way of
    /// [`Self::handle_chat_status`], but a cloud is ready at once and says
    /// nothing, so the previous engine's window went on deciding when
    /// compaction fired (docs/research/openrouter-mode.md §4.1, §9 A2) — and a
    /// gateway, where another model is one field away, would have kept the
    /// previous model's window and sampling list.
    fn refresh_chat_engine(&mut self) {
        // A different engine has a different context window, and an answer from
        // the previous one must not be carried over — nor an in-flight one
        // applied when it lands (spec §6.7). Asked again at once, not at the first
        // turn: a command may read the answer before any turn runs.
        self.refresh_engine_facts();
        // The same for the model it is running: the previous server's name must
        // not survive onto the new one's messages (spec §11.3).
        self.refresh_model_name();
        // And its slot count: the hint must not describe the previous server.
        self.refresh_engine_slots();
    }

    /// The chat server's readiness flipped. A method rather than the loop's arm so
    /// the order it keeps can be tested where it lives (docs/lessons.md §2): the
    /// engine's facts are asked again **now**, not at the next turn — a gateway that
    /// was unreachable at startup and came up later must not leave `/continue`
    /// answering from silence (docs/history/gateway-images-and-continue.md §4, H2.1).
    pub(super) fn handle_chat_status(&mut self, status: ServerStatus) {
        self.engines.set_chat_status(status);
        // Readiness flipped, so the engine may answer differently now: a server
        // that was down could not report its context window or its catalogue, and
        // one that just came up can. The channel only carries flips, so this is not
        // a per-probe cost. See `ContextDiscovery`.
        self.refresh_engine_facts();
        // And a server that just came up can now say what it loaded, where a
        // moment ago it could not (`ModelDiscovery`).
        self.refresh_model_name();
        // Likewise its slot count (the `sessions` hint).
        self.refresh_engine_slots();
        self.emit_server_status();
        self.relaunch_dead_managed_servers();
        // An engine that just came up can answer the follow-up waiting in the open
        // conversation (spec §9.3.6).
        if let Some(open) = self.active_id {
            self.maybe_wake_followup(open);
        }
        // And the messenger's messages that were told it was not ready.
        if self.engines.backend_if_ready(self.ui_locale()).is_ok() {
            self.bridge_engine_ready();
        }
    }

    /// (Re-)raises the embedding server from `config.embed` and emits a status snapshot
    /// (the embeddings chip in the status line appears/disappears based on the setting).
    pub(super) fn apply_embed_settings(&mut self) {
        let loc = self.ui_locale();
        let dress = self.embedder_dress();
        self.engines.apply_embed(
            &self.config.embed,
            &self.config.api_keys,
            &self.config.openrouter,
            loc,
            dress,
        );
        self.emit_server_status();
    }

    /// What goes around the embedder the supervisor built, as the settings
    /// stand now. Taken by every road that installs one
    /// ([`EngineManager::apply_embed`]) — start-up, a settings edit, a relaunch.
    ///
    /// [`EngineManager::apply_embed`]: super::engines::EngineManager::apply_embed
    pub(super) fn embedder_dress(&self) -> super::engines::EmbedderDress {
        let convention = self.config.embed.convention;
        let model = self.config.embed.active_model_name();
        let (storage, loc, evt_tx) = (self.storage.clone(), self.ui_locale(), self.evt_tx.clone());
        // Two decorators, and the order is load-bearing:
        //
        //   EmbedGuard { PrefixedEmbedder { real embedder } }
        //
        // The prefixer applies the model's input convention (`query:`/`passage:`
        // and relatives). It goes *inside* the guard so the guard's own canary
        // and calibration probes pass through it: that is what makes a
        // convention switch read as the change of vector space it really is, and
        // what keeps the similarity calibration measured in the same dressing
        // the real text gets (docs/research/embedding-input-prefixes.md §3–§4).
        //
        // The guard itself: stored vectors are only comparable to a query from
        // the same model, and dimensionality cannot establish that (see
        // `embed_guard`). Rebuilding both here re-arms the check whenever the
        // embedding settings change — exactly when the model is most likely to
        // have been swapped. The check is lazy (embeddings have no readiness
        // probe, ADR 0002).
        Box::new(move |built| {
            let prefixed = std::sync::Arc::new(crate::shared::embed_prefix::PrefixedEmbedder::new(
                built, convention,
            ));
            std::sync::Arc::new(super::embed_guard::EmbedGuard::new(
                prefixed, storage, model, convention, loc, evt_tx,
            ))
        })
    }

    /// Revives a **managed** server whose process is gone.
    ///
    /// Only managed servers are relaunched: we own the process, and a dead child
    /// leaves a port that no amount of probing will revive. An external or cloud
    /// server is someone else's to restart — its monitor keeps polling and picks the
    /// recovery up on its own.
    ///
    /// Called after every status update, so a relaunch that fails simply produces the
    /// next `Disconnected` and the next attempt, until `RestartBudget` (in `engines`)
    /// stops it. A launch that fails *synchronously* (a missing model file — the preflight check;
    /// a port a stranger holds) is skipped: retrying it would be pointless until the
    /// settings change. It posts no status of its own, but another server's report
    /// used to bring it here all the same — a refused launch was "relaunched" and
    /// refused again until the budget ran out. See docs/server-health-monitoring.md, F4.
    pub(super) fn relaunch_dead_managed_servers(&mut self) {
        let loc = self.ui_locale();
        let now = std::time::Instant::now();
        let mut relaunched = false;

        let chat_managed = self.config.engine.mode == ServerMode::Managed;
        if chat_managed && self.needs_relaunch(Server::Chat, now) {
            tracing::warn!("managed chat server is down — relaunching");
            self.engines.apply_chat(
                &self.config.engine,
                &self.config.api_keys,
                &self.config.openrouter,
                loc,
            );
            relaunched = true;
        }
        if self.config.embed.mode == ServerMode::Managed && self.needs_relaunch(Server::Embed, now)
        {
            tracing::warn!("managed embedding server is down — relaunching");
            let dress = self.embedder_dress();
            self.engines.apply_embed(
                &self.config.embed,
                &self.config.api_keys,
                &self.config.openrouter,
                loc,
                dress,
            );
            relaunched = true;
        }
        if self.config.impersonation_engine.mode == ImpersonationMode::Managed
            && self.needs_relaunch(Server::Impersonation, now)
        {
            tracing::warn!("managed impersonation server is down — relaunching");
            self.engines.apply_impersonation(
                &self.config.impersonation_engine,
                &self.config.api_keys,
                &self.config.openrouter,
                loc,
            );
            relaunched = true;
        }
        if relaunched {
            self.emit_server_status(); // the chip returns to "connecting…"
        }
    }

    /// Whether `server` is down and its crash-loop budget still allows a relaunch.
    /// Consumes a budget slot when it answers `true`.
    fn needs_relaunch(&mut self, server: Server, now: std::time::Instant) -> bool {
        if !matches!(
            self.engines.status_of(server),
            ServerStatus::Disconnected(_)
        ) || self.engines.launch_refused(server)
        {
            return false;
        }
        if self.engines.allow_relaunch(server, now) {
            return true;
        }
        tracing::warn!(
            ?server,
            "relaunch budget exhausted — leaving it disconnected"
        );
        false
    }

    /// (Re-)raises the impersonation server from `config.impersonation_engine`. In
    /// `shared` mode a separate server isn't needed — the assistant's chat server is reused.
    pub(super) fn apply_impersonation_settings(&mut self) {
        let loc = self.ui_locale();
        self.engines.apply_impersonation(
            &self.config.impersonation_engine,
            &self.config.api_keys,
            &self.config.openrouter,
            loc,
        );
        self.emit_server_status();
    }

    /// (Re-)raises MCP servers from `config.mcp`, **per server**: one whose launch is
    /// unchanged keeps running, one whose launch changed is restarted, removed and
    /// switched-off ones are stopped, new ones started (docs/research/mcp-2026.md §8,
    /// [`super::mcp::McpManager::apply`]); tools of started ones arrive via `Ready`
    /// events. The registry is rebuilt right away — wrappers of stopped servers (dead
    /// connections) leave it immediately.
    pub(super) fn apply_mcp_settings(&mut self) {
        let loc = self.ui_locale();
        self.mcp.apply(&self.config.mcp, &self.config.api_keys, loc);
        self.rebuild_registry();
    }
}
