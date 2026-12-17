//! UI ↔ orchestrator exchange contract: commands and events.
//! Unidirectional data flow, see spec §4.4.

use uuid::Uuid;

use crate::entities::attachment::AttachmentInfo;
use crate::entities::chat::{ChatSummary, FeedView};
pub use crate::entities::feed_landing::{FeedLanding, FeedPlace};
pub use crate::entities::live_turn::{LivePartial, LiveTool, LiveTurn};
use crate::entities::message::{Message, MessageRole};
use crate::entities::message_image::ImageInfo;
use crate::entities::profile::{CharacterNames, Profile, ProfileSummary};
pub use crate::entities::subagent::{ChildView, RunProgressKind, SubagentProgress};
pub use crate::entities::task::{AppTask, BackgroundKind, TASK_LANDED_CAP, TaskList, TaskRun};
use crate::features::chat_search_sort::SortMode;
pub use crate::features::file_command::FileProgress;
pub use crate::features::image_command::ImageProgress;
use crate::features::profiles::ProfileEdit;
pub use crate::features::rag_ingest::RagProgress;
pub use crate::features::tools::confirm::ToolDecision;
use crate::shared::api::FinishReason;
use crate::shared::config::AppConfig;
pub use crate::shared::server::{ServerStatus, ServerStatuses};

/// Raw pixels taken off the system clipboard (`arboard::ImageData`): RGBA8, row-major.
///
/// Deliberately un-encoded at this point. Turning a screenshot into a png costs tens of
/// milliseconds, and the clipboard is read on the **input thread** — so the encode is left
/// to the orchestrator's blocking pool, where every other image already goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipboardImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    /// The person's own name for it (`/image paste <name>`), as typed — `None` from
    /// `Ctrl+V` and a bare `/image paste` (docs/research/pasted-image-names.md F7).
    pub name: Option<String>,
}

/// Command from UI to orchestrator.
#[derive(Debug, Clone)]
pub enum AppCommand {
    /// Send the user's message to the active chat and start generation.
    SendMessage(String),
    /// The user's answer to an [`AppEvent::ToolConfirmRequest`]. Routed into the
    /// running generation task; a reply whose `generation_id` is not the turn in
    /// flight is dropped (spec §9.8).
    ConfirmTool {
        generation_id: Uuid,
        call_id: String,
        decision: ToolDecision,
    },
    /// Save the input box draft in the active chat (unsaved text). UI sends this
    /// on every input change; the orchestrator writes it to the chat file with a debounce.
    /// See spec §11.7.
    SetDraft(String),
    /// Save the feed's collapse state on the active chat (`Ctrl+T` — "thoughts",
    /// `Ctrl+O` — tool calls). Like [`AppCommand::SetDraft`]: written with the
    /// save debounce, `modified_at` untouched — a view toggle must not bump the
    /// chat up the list. See spec §11.3, docs/history/feed-collapse.md.
    SetFeedView(FeedView),
    /// Store whether the chat list shows this chat's sub-agent transcripts
    /// (`Ctrl+O` in the list, `/subagents` in the chat). Addressed by id — the
    /// list toggles any row's chat, not only the active one; a transcript's id
    /// resolves to its parent, like [`AppCommand::SetFeedView`]'s sharing.
    /// Written with the save debounce, `modified_at` untouched — a view toggle
    /// must not bump the chat up the list. See spec §11.2.
    SetChildrenExpanded { id: Uuid, expanded: bool },
    /// Stop a sub-agent run that is out in the **background** (`/subagents
    /// stop [n]`, spec §9.3.2): `id` is the run's own id. The run's token is
    /// cancelled and it lands as `cancelled` through the same route every
    /// end takes; an id that names no running background run is ignored.
    StopSubagentRun { id: Uuid },
    /// Stop one of the app's own silent tasks (`F6` on its row of the tasks
    /// screen, spec §11.10): the slot's token is cancelled and the task
    /// lands as *cancelled* through the outcome route every end takes —
    /// the failure streak untouched, the window skipped; a kind with no
    /// task running is ignored (docs/research/stop-silent-task.md §3).
    StopBackgroundTask { kind: BackgroundKind },
    /// Regenerate the last assistant reply: everything after the last user
    /// message leaves the line as a branch, and generation restarts from the
    /// same request.
    RegenerateLast,
    /// Resume the last interrupted assistant reply in place (`/continue`,
    /// spec §6.4): prefill the trailing partial and append what arrives into
    /// the same message; a tool-result tail resumes the agentic loop instead.
    ContinueLast,
    /// Take back the last exchange (the assistant's reply together with the user
    /// message that triggered it): it leaves the line as a branch, and the
    /// user's text is restored into the input box (`RestoreInput`).
    DeleteLastExchange,
    /// Fork the open conversation at the bubble that shows `message`
    /// (`/fork N`, docs/research/chat-branches.md §3.6): what followed is
    /// parked as a branch, and the person's own message, when the fork is at
    /// one, returns to the input box (`RestoreInput`). The screen resolves N to
    /// the id of a message the numbered bubble carries, so what the person saw
    /// numbered is what is acted on.
    ForkAt { message: Uuid },
    /// Put a parked variant of the open conversation on the line
    /// (`/branch N K`, a click on a variants mark; research §3.6–§3.7):
    /// `first` is the variant's first message, which names it.
    SwitchBranch { first: Uuid },
    /// Open the editing mode on the bubble that shows `message` (`/edit N`,
    /// `↑` in an empty box; docs/research/message-edit.md §3.4): the
    /// orchestrator picks the stored message the bubble's text lives in and
    /// answers [`AppEvent::OpenEdit`] with its text, or a notice saying why
    /// the bubble is not edited. Reads only.
    EditOpen { message: Uuid },
    /// Replace the text of the line's message `message` where it stands
    /// (research §3.5): nothing is cut or parked, and the feed is rebuilt on
    /// the message.
    EditMessage { message: Uuid, text: String },
    /// Cancel the current generation.
    Cancel,
    /// Write a message on the user's behalf (impersonation, `Ctrl+U`). `seed` —
    /// text already typed into the field (the model continues it; empty — writes from scratch).
    /// The result streams via `Impersonation*` events. See spec §11.8.
    Impersonate { seed: String },
    /// Cancel the current impersonation.
    CancelImpersonation,
    /// Create a new chat from a profile (by `id`; `None` — the default profile).
    NewChat { profile_id: Option<Uuid> },
    /// Make a chat active (load it into the feed).
    SwitchChat(Uuid),
    /// Make a chat active **and put the feed on one of its messages** (a jump
    /// from a search hit). Same activation as `SwitchChat`, plus a focus carried
    /// through `ChatActivated`; a message the feed doesn't show (a `Tool`/
    /// `System` one) simply lands at the tail. See docs/history/chat-search-stage2.md §3.
    OpenChatAt {
        chat: Uuid,
        message: Uuid,
        /// The query the hit came from — its matches are highlighted inside the
        /// focused message (fork S3(b)). Empty when there is nothing to
        /// highlight.
        query: String,
    },
    /// Make a chat active with the feed **where the screen asks**
    /// (docs/research/feed-landing.md §3.2): the first row for a followed
    /// `chat://` reference, the place it was followed from on the way back.
    /// Same activation as `SwitchChat`, which is this with the tail. Sent for
    /// the open chat, it moves the feed — unless the landing is the tail,
    /// which is a plain switch and so a no-op.
    OpenChat { chat: Uuid, landing: FeedLanding },
    /// Make a chat active and put the feed on its **first message matching
    /// `query`** (`Enter` in the chat list's content mode). The orchestrator
    /// resolves the message: it owns both the index and the chat, so only it
    /// can order the matches by real chat position. A chat whose match cannot
    /// be resolved simply opens at the tail, exactly like a plain switch.
    OpenChatAtFirstMatch { chat: Uuid, query: String },
    /// Rename a chat.
    RenameChat { id: Uuid, title: String },
    /// Auto-title a chat: the model reads the conversation (or part of it) and comes up
    /// with a title. The request runs as a background task; the result is a `ChatRenamed`
    /// event.
    AutoRenameChat(Uuid),
    /// Clone a chat (a copy of the messages and settings).
    CloneChat(Uuid),
    /// Copy the chat's conversation to the clipboard — the whole of it, or its
    /// first or last messages (`range`, spec §11.2). The orchestrator builds the
    /// text (it owns `Chat`) and emits `CopyToClipboard` (`CopyExcerpt` for a
    /// part); writing to the clipboard is a UI-layer concern.
    CopyChat {
        id: Uuid,
        range: crate::features::chat_export::CopyRange,
    },
    /// Write the chat's conversation to a file (`/export`). Unlike
    /// [`AppCommand::CopyChat`] the orchestrator finishes the job itself: it owns
    /// `Chat` *and* the disk, and the answer is a path, not content. Reports
    /// through `Notice`/`Error`. See docs/history/chat-export-file.md.
    ExportChat {
        id: Uuid,
        format: crate::features::export_command::ExportFormat,
        path: Option<String>,
    },
    /// Soft-delete a chat.
    DeleteChat(Uuid),
    /// Full-text search over chat **content** (the chat list's content mode,
    /// `Ctrl+F`). The argument is the **raw** user query: escaping it into a
    /// valid FTS5 query is the orchestrator's job, so that rule lives in one
    /// place (`features::chat_search::to_fts_query`; FSD — see
    /// docs/research/chat-content-search.md §4, §7a). The result is a
    /// [`AppEvent::ChatSearchResults`] event.
    SearchChats(String),
    /// Full-text search over chat content answered at **message** level (the
    /// chat list's `Ctrl+G`) — the query is raw, escaped by the orchestrator
    /// exactly like [`AppCommand::SearchChats`]. The result is a
    /// [`AppEvent::MessageSearchResults`] event. See docs/history/chat-search-stage2.md.
    SearchMessages { query: String, sort: SortMode },
    /// Create a new profile (the UI section is M8; the command is needed for
    /// operations/tests).
    CreateProfile {
        name: String,
        system_message: String,
    },
    /// Soft-delete a profile with a cascade onto its chats (notes/RAG are excluded).
    DeleteProfile(Uuid),
    /// Fork the active conversation's profile (`/profile fork`, spec §10): a
    /// new profile with its settings and its memory — notes, knowledge base,
    /// self-model and its history — and none of its chats. `None` — the
    /// default name.
    ForkProfile { name: Option<String> },
    /// Swap the active chat's greeting for its profile's next one (`None`) or
    /// its `n`th, 1-based (`/greeting [N]`, spec §10) — only while the chat
    /// holds nothing but a greeting.
    SwapGreeting { pick: Option<usize> },
    /// The active chat's own system message (`/system [text|reset|clear]`,
    /// spec §10) — the copy it took from its profile at creation. `Show` is
    /// answered with a `RestoreInput` holding `/system <text>` (or a notice
    /// when there is none), every edit with a notice; the profile is left as
    /// it is.
    ChatSystem(crate::features::profile_command::ChatSystemEdit),
    /// Replace the whole config (settings screen). The orchestrator saves it,
    /// restarts the server/registry if needed, and re-emits it. See spec §11.6.
    /// `Box` — `AppConfig` is large, don't bloat the enum.
    UpdateConfig(Box<AppConfig>),
    /// Apply profile edits (settings screen). `Box` — `ProfileEdit` carries
    /// large fields (the system message).
    UpdateProfile { id: Uuid, edit: Box<ProfileEdit> },
    /// Index a file or directory into the active profile's knowledge base (RAG)
    /// (the `/rag add <path> [-r]` command). Runs as a background task; progress
    /// arrives via `RagProgress` events. See spec §9.3.
    RagAdd { path: String, recursive: bool },
    /// Remove a file or directory (and everything under it) from the active
    /// profile's knowledge base (the `/rag remove <path>` command). The result is a
    /// `RagProgress` event.
    RagDelete { path: String },
    /// Show the active profile's knowledge-base sources (the `/rag list` command).
    /// The result is a `RagProgress::Listed` event.
    RagList,
    /// Reindex the active profile's knowledge base (the `/rag rebuild` command):
    /// re-chunk and re-embed the stored sources. Runs as a background task;
    /// progress — via `RagProgress` events. See spec §9.3.
    RagRebuild,
    /// Re-embed every stored vector with the current embedding model
    /// (`/reindex`). Unlike `RagRebuild` this is **DB-global** and re-embeds
    /// **in place**: no re-chunking, no source text needed, so it also repairs
    /// legacy rows whose file is gone and attachment indexes that would
    /// otherwise only come back on re-attach. See
    /// docs/research/embedding-model-change-reindex.md §8.1.
    Reindex,
    /// Compress the older part of the active chat into a rolling summary
    /// (`/compact`, spec §6.7). Refused when the master switch is off.
    Compact,
    /// Attach a file to the active chat (the `/file attach <path>` command).
    /// Reading/extracting the text runs as a background task; the result arrives
    /// as a `FileProgress` event. See docs/file-attachments.md, spec §9.7.
    FileAttach { path: String },
    /// Remove an attachment from the active chat by display name, path, or `#N`
    /// (the `/file remove <target>` command).
    FileRemove { target: String },
    /// Show the active chat's attachments and stored files (the `/file list` command). The result
    /// is a `FileProgress::Listed` event.
    FileList,
    /// Open one of the active chat's files in the desktop environment (the
    /// `/file open <name|#N>` command, fork F9 of docs/history/sandbox-file-exchange.md).
    /// The handle is the one `/file list` shows; the launch runs on the blocking
    /// pool and the outcome arrives as a `FileProgress` event.
    FileOpen { target: String },
    /// Open the active chat's stored-files folder (the `/file folder` command).
    FileFolder,
    /// Show the text of one of the active chat's files in the feed (the
    /// `/file view <name|#N>` command, docs/research/file-view-and-story-text.md §3.1).
    /// The text arrives as `FileProgress::Viewed`.
    FileView { target: String },
    /// Write one of the active chat's files to disk (the `/file save <name|#N> [path]`
    /// command, §3.2): the line after `save`, split against the chat's list.
    FileSave { line: String },
    /// The active chat's stories as whole texts (the `/story` command, §3.3).
    Story(crate::features::story_command::StoryCommand),
    /// What the commands of a family may name in the active chat, for the list over the
    /// input box (docs/research/command-completion.md §3.11). Asked as the command is
    /// typed; the answer is an `AppEvent::CommandValues`.
    CommandValues(crate::features::command_values::Asked),
    /// Read the folder a path is being typed in, for the same list (§3.12 there): `command`
    /// is what takes the path, `folder` the path as far as its last separator. The answer is
    /// an `AppEvent::FolderRead`.
    ReadFolder {
        command: &'static crate::features::command_catalog::Row,
        folder: String,
    },
    /// Attach a code project to the active chat (the `/project attach <dir>`
    /// command). The directory is checked and canonicalized synchronously — it
    /// is a `stat`, not a read — and the result arrives as a `ProjectProgress`
    /// event. See docs/history/code-workspace.md, spec §9.12.
    ProjectAttach { path: String },
    /// Detach the active chat's code project (the `/project detach` command).
    ProjectDetach,
    /// Report the active chat's code project (the `/project status` command).
    ProjectStatus,
    /// Build what the assistant changed in the active chat's project, for the
    /// changes screen (`F4` / `/changes`, spec §9.12). The result arrives as a
    /// `WorkspaceChanges` event.
    OpenChanges,
    /// Put one file back to how it was before the assistant first touched it,
    /// then re-send the change set. Confirmed on the screen, so this is the
    /// decision already taken.
    RevertWorkspaceFile { path: String },
    /// Set, show or clear one of the project's build/run/test command slots
    /// (spec §9.12). The result arrives as a `ProjectProgress` event.
    ProjectSlot {
        slot: crate::entities::workspace::CommandSlot,
        action: crate::features::project_command::SlotAction,
    },
    /// Stage an image for the next message (the `/image attach <path>` command).
    /// Reading, decoding and downscaling run as a background task; the result arrives as
    /// an `ImageProgress` event. See spec §9.10.
    ImageAttach { path: String },
    /// Unstage an image by display name, path, or `#N` (`/image remove <target>`).
    ImageRemove { target: String },
    /// Show what is staged for the next message (`/image list`). The result is an
    /// `ImageProgress::Listed` event.
    ImageList,
    /// Draw a picture with the picture slot's provider, keep it in the active
    /// chat's files and stage it for the next message (`/image generate`, spec
    /// §9.15). The drawing runs as a background task; the outcome arrives as
    /// `ImageProgress` events.
    ImageGenerate {
        prompt: String,
        aspect: crate::shared::image_gen::Aspect,
    },
    /// Stage an image read off the system clipboard (`Ctrl+V`, `/image paste`).
    ///
    /// Carries the pixels rather than a request to read them: the `arboard` client lives
    /// in `runtime` (a UI-layer side effect, like `CopyToClipboard`), so by the time the
    /// orchestrator is involved the clipboard has already been consulted. `Box` — an
    /// uncompressed screenshot is megabytes, and every other variant would pay for it.
    ImagePaste(Box<ClipboardImage>),
    /// Stage the picture files a file manager put on the clipboard (`Ctrl+V`, `/image
    /// paste` — docs/research/pasted-image-names.md A1): each as `/image attach <path>`
    /// would, under its own name. One command for the whole selection, so the per-message
    /// cap is applied to the batch once rather than to each file before any has landed.
    ImagePasteFiles { paths: Vec<std::path::PathBuf> },
    /// Speak the active chat's messages (the `/tts [N|all]` command). The orchestrator
    /// (the owner of `Chat`) takes a **snapshot** of the conversation at command time and
    /// starts a background synthesis/playback task. A new command interrupts the current
    /// playback. See spec §11.9, docs/research/tts.md §7.
    Tts(crate::features::tts_command::TtsScope),
    /// Stop speech playback and clear the queue (the `/tts stop` command).
    TtsStop,
    /// Pause playback, keeping the queue (the `/tts pause` command).
    TtsPause,
    /// Resume paused playback (the `/tts resume` command).
    TtsResume,
    /// Request a snapshot of everything the app is doing in the background —
    /// the tasks screen's rows (`F7` / `/tasks`, spec §11.10). The
    /// orchestrator answers with an [`AppEvent::TaskList`]; it also emits one
    /// unasked whenever the rows change, so this is the screen's opening
    /// request and its refresh after coming back, nothing more.
    RequestTasks,
    /// Request a snapshot of the active profile's "self-model" (for the viewer screen,
    /// `F3`). The orchestrator (the owner of `Storage`) responds with a `SelfModelView`
    /// event.
    RequestSelfModel,
    /// Apply a manual edit to the active profile's "self-model" (the `F3` UI editor).
    /// The orchestrator applies it, saves, and re-emits the updated `SelfModelView`.
    UpdateSelfModel(crate::entities::self_model::SelfModelEdit),
    /// Request the active profile's self-model history (`H` on the `F3`
    /// screen, spec §17.9). Answered with [`AppEvent::SelfModelHistory`].
    RequestSelfModelHistory,
    /// Request a snapshot of the active profile's notes for the notes screen
    /// (`/notes`, spec §11.11): every note with its links and trace, and what
    /// this conversation's prompt carries. Answered with [`AppEvent::NotesView`].
    RequestNotes,
    /// Cancels a pending follow-up the companion planned (the tasks screen's `Del`,
    /// spec §9.3.6, §11.10).
    CancelFollowup(Uuid),
    /// The terminal's window gained (`true`) or lost focus — what a notification
    /// asks before it is sent (spec §11.12).
    TerminalFocus(bool),
    /// Apply an edit from the notes screen (text, tags, delete); the
    /// orchestrator answers with a fresh [`AppEvent::NotesView`].
    EditNote(crate::entities::note::NoteEdit),
    /// Confirm a changed tool catalog for an MCP server (TOFU
    /// reconfirmation from the settings' review window): register the held-back
    /// tools and persist the new pin and catalog. `hash` names the catalog the
    /// window showed; one no longer pending is not confirmed (spec §9.6,
    /// docs/research/mcp-2026.md §9, S3b).
    ConfirmMcpCatalog { server: String, hash: String },
    /// Store a secret entered in settings — a cloud provider's API key, the
    /// backup password, or an MCP server's environment value. The orchestrator
    /// encrypts it with the machine key and puts it into `config.api_keys`:
    /// plaintext lives only along this path and in the consumer (the HTTP client,
    /// the archive, the child process), never on disk. An empty `value` deletes
    /// it. Separate from `UpdateConfig` precisely so the secret never travels in
    /// a config snapshot. See `shared::secrets`, docs/research/api-key-storage.md.
    SetSecret {
        key: crate::shared::secrets::SecretKey,
        value: String,
    },
    /// Restart one MCP server (Enter on its row in settings when there is no
    /// catalog to confirm). An action, not a config edit: an identical config is
    /// not re-applied (`McpManager::is_current`), so a server that exhausted its
    /// restart budget has no other way back. See spec §9.6.
    ReconnectMcpServer(String),
    /// Import MCP servers from an ecosystem `mcpServers` JSON file (the argument
    /// is the path). Parsed by the orchestrator, not the screen: it is the sole
    /// writer of `settings.json` and the only layer allowed to touch the literal
    /// secrets such a file carries. See docs/history/mcp-server-editor.md §9.
    ImportMcpServers(String),
    /// Ask the provider for its model catalogue, for one settings row
    /// ([docs/research/model-picker.md](../../docs/research/model-picker.md)).
    ///
    /// **The only thing the UI asks the network for.** Every other fact about an
    /// engine reaches the screens as an event they never requested
    /// ([`AppEvent::EngineSlots`], [`AppEvent::EngineSamplingFields`]); this one
    /// is a keypress, and it is sent only when the user opens the picker (fork
    /// F4) — the app makes no catalogue request nobody asked for. The answer is
    /// [`AppEvent::ModelCatalogue`]; no key travels on this channel, since the
    /// orchestrator resolves the slot's own from the config it already holds.
    ListModels(crate::shared::api::catalogue::ModelSlot),
    /// `/local`: look for Ollama and LM Studio on this machine now, whatever is
    /// configured (docs/research/local-servers.md F3). The answer is
    /// [`AppEvent::LocalServers`], or a note when nothing answered.
    FindLocalServers,
    /// A row of the *Local servers* list was picked: the orchestrator writes it
    /// into the settings — the chat's external section, and the embedder's when
    /// that is still not configured (F5).
    UseLocalServer(crate::shared::api::local_servers::LocalOffer),
    /// Shut down (the orchestrator stops).
    Quit,
    /// `/bridge [pair|unpair]` (spec §11.13): the messenger bridge of the open
    /// chat's profile — its state, a pairing code, or the account forgotten.
    Bridge(crate::features::bridge::BridgeAction),
}

impl AppCommand {
    /// Does this command **work on the open conversation** — change what it
    /// stores, or start a turn in it?
    ///
    /// The one consumer is the `Esc` back-stack (`app::runtime::Back`): a way
    /// back exists for someone who is *looking* at the chat they drilled into,
    /// and stops making sense the moment they start working in it. See the
    /// clearing funnel in `app::runtime::dispatch`.
    ///
    /// Deliberately an **exhaustive match** rather than a list of the few
    /// interesting variants: a new command then cannot join the enum without
    /// someone deciding which side it falls on — the compiler asks. The rule is
    /// narrow on purpose. Reading (`FileList`, `CopyChat`, `Tts*`), looking
    /// (`SetFeedView`), typing without sending (`SetDraft`) and staging for the
    /// *next* message (`Image*` — turn-scoped, never stored) all leave the way
    /// back alone; a chat switch is not here at all, because activation already
    /// has its own funnel.
    pub fn works_on_the_open_chat(&self) -> bool {
        match self {
            // Starts a turn in this conversation.
            AppCommand::SendMessage(_)
            | AppCommand::RegenerateLast
            | AppCommand::ContinueLast
            | AppCommand::Impersonate { .. }
            // Changes what the conversation stores.
            | AppCommand::DeleteLastExchange
            | AppCommand::ForkAt { .. }
            | AppCommand::SwitchBranch { .. }
            | AppCommand::EditMessage { .. }
            | AppCommand::SwapGreeting { .. }
            // Ends a background run: its record lands as cancelled.
            | AppCommand::StopSubagentRun { .. }
            | AppCommand::Compact
            | AppCommand::FileAttach { .. }
            | AppCommand::FileRemove { .. }
            // A drawn picture is kept in the chat's files, which the chat
            // stores — not only staged, as an attached image is.
            | AppCommand::ImageGenerate { .. }
            // Attaching or detaching a project changes what this chat's turns
            // can reach, and is stored in the chat file.
            | AppCommand::ProjectAttach { .. }
            | AppCommand::ProjectDetach => true,

            // Setting or clearing a command slot writes to the chat file, and is
            // work *in* this conversation; asking what a slot holds only reads.
            AppCommand::ProjectSlot { action, .. } => !matches!(
                action,
                crate::features::project_command::SlotAction::Show
            ),
            AppCommand::RevertWorkspaceFile { .. } => true,
            // Replacing the chat's own system message changes what it stores
            // and what its next reply reads; asking to see it only reads.
            AppCommand::ChatSystem(edit) => {
                *edit != crate::features::profile_command::ChatSystemEdit::Show
            }

            // Reading the conversation out to a file changes nothing in it —
            // the same side as `CopyChat`.
            AppCommand::ExportChat { .. }
            // Reporting the project reads it and changes nothing, the side
            // `FileList` is on — and so is looking at what changed. Reverting a
            // file writes to the user's project, but not to the conversation:
            // it is work *on the chat's project*, which is the same side as
            // setting a command slot.
            | AppCommand::ProjectStatus
            | AppCommand::OpenChanges
            // Opening the editing mode reads a message's text; the edit
            // itself is the other side.
            | AppCommand::EditOpen { .. }
            | AppCommand::ConfirmTool { .. }
            | AppCommand::SetDraft(_)
            | AppCommand::SetFeedView(_)
            | AppCommand::SetChildrenExpanded { .. }
            // Stops one of the app's own tasks: nothing in the conversation
            // changes (docs/research/stop-silent-task.md §3.3).
            | AppCommand::StopBackgroundTask { .. }
            | AppCommand::Cancel
            | AppCommand::CancelImpersonation
            | AppCommand::NewChat { .. }
            | AppCommand::SwitchChat(_)
            | AppCommand::OpenChat { .. }
            | AppCommand::OpenChatAt { .. }
            | AppCommand::OpenChatAtFirstMatch { .. }
            | AppCommand::RenameChat { .. }
            | AppCommand::AutoRenameChat(_)
            | AppCommand::CloneChat(_)
            | AppCommand::CopyChat { .. }
            | AppCommand::DeleteChat(_)
            | AppCommand::SearchChats(_)
            | AppCommand::SearchMessages { .. }
            | AppCommand::CreateProfile { .. }
            | AppCommand::DeleteProfile(_)
            | AppCommand::ForkProfile { .. }
            | AppCommand::UpdateConfig(_)
            // Asking a provider what models it serves is a settings-screen
            // question about an engine, not work in any conversation.
            | AppCommand::ListModels(_)
            // Looking for a local server, and writing the pick into the
            // settings, are config questions too.
            | AppCommand::FindLocalServers
            | AppCommand::UseLocalServer(_)
            // The messenger bridge is the profile's, not this conversation's:
            // its state, a pairing code, an account forgotten.
            | AppCommand::Bridge(_)
            | AppCommand::UpdateProfile { .. }
            | AppCommand::RagAdd { .. }
            | AppCommand::RagDelete { .. }
            | AppCommand::RagList
            | AppCommand::RagRebuild
            | AppCommand::Reindex
            | AppCommand::FileList
            | AppCommand::FileOpen { .. }
            | AppCommand::FileFolder
            | AppCommand::FileView { .. }
            | AppCommand::FileSave { .. }
            | AppCommand::Story(_)
            // Asked by the list over the box while a command is typed.
            | AppCommand::CommandValues(_)
            | AppCommand::ReadFolder { .. }
            | AppCommand::ImageAttach { .. }
            | AppCommand::ImageRemove { .. }
            | AppCommand::ImageList
            | AppCommand::ImagePaste(_)
            | AppCommand::ImagePasteFiles { .. }
            | AppCommand::Tts(_)
            | AppCommand::TtsStop
            | AppCommand::TtsPause
            | AppCommand::TtsResume
            | AppCommand::RequestTasks
            | AppCommand::RequestSelfModel
            | AppCommand::UpdateSelfModel(_)
            | AppCommand::RequestSelfModelHistory
            | AppCommand::RequestNotes
            | AppCommand::EditNote(_)
            | AppCommand::CancelFollowup(_)
            | AppCommand::TerminalFocus(_)
            | AppCommand::ConfirmMcpCatalog { .. }
            | AppCommand::SetSecret { .. }
            | AppCommand::ReconnectMcpServer(_)
            | AppCommand::ImportMcpServers(_)
            | AppCommand::Quit => false,
        }
    }
}

/// Event from the orchestrator to UI. This is the only way UI updates its read-only
/// projection.
#[derive(Debug, Clone)]
pub enum AppEvent {
    /// Bytes for the terminal: a notification's escape and bell, for someone
    /// not looking (spec §11.12). The runtime writes them between frames.
    TerminalAttention(String),
    /// The status of one of the servers changed — a snapshot of all of them (chat/
    /// embeddings/impersonation).
    ServerStatus(ServerStatuses),
    /// The full list of visible chats (for the overlay). Sent whenever the set changes.
    ChatList(Vec<ChatSummary>),
    /// A chat's title changed (manual/auto rename). UI updates the active chat's
    /// feed header without a rebuild (`ChatList` updates the list).
    ChatRenamed { id: Uuid, title: String },
    /// The result of a content search (a reply to [`AppCommand::SearchChats`]):
    /// the chats having at least one matching message. `query` is echoed back so
    /// a late reply can be told from the current one.
    ///
    /// `chat_ids: None` means **"not a searchable query — do not filter"**
    /// (nothing survived trigram's 3-character floor, or the query failed).
    /// Deliberately an `Option` rather than "all the ids": the event must never
    /// claim that every chat matched.
    ChatSearchResults {
        query: String,
        chat_ids: Option<Vec<Uuid>>,
    },
    /// The result of a message-level content search (a reply to
    /// [`AppCommand::SearchMessages`]): matching messages **grouped by chat**
    /// (fork S2), chats in the chat list's order, messages in chat order.
    /// `query` is echoed back so a late reply can be told from the current one.
    ///
    /// `total` is the true number of matching messages, which may exceed the
    /// hits carried here ([`crate::features::chat_search::HIT_CAP`]) — the screen shows
    /// "showing N of M" rather than truncating silently.
    MessageSearchResults {
        query: String,
        groups: Vec<crate::features::chat_search::SearchGroup>,
        total: usize,
    },
    /// An error from a chat-list operation (auto-title/delete/clone). Shown in
    /// the list overlay's dedicated status area (not the chat feed), if it's open.
    ChatListError(String),
    /// Write text to the clipboard (a UI-layer side effect). The orchestrator built
    /// the chat conversation text; runtime writes it to the clipboard and sends a
    /// confirmation/error to the overlay.
    CopyToClipboard(String),
    /// Like [`AppEvent::CopyToClipboard`], for part of a conversation
    /// (`/copy first|last N`): the confirmation names how many messages it
    /// took (docs/research/block-fold-and-partial-copy.md §3.6).
    CopyExcerpt { text: String, messages: usize },
    /// The full list of visible profiles (for the selection overlay when creating a
    /// chat).
    ProfileList(Vec<ProfileSummary>),
    /// A full settings snapshot for the settings screen (config + full profiles).
    /// Sent on startup and after any config/profile edit. See spec §11.6.
    /// `language_locked` — ids of profiles whose scaffold language (axis A,
    /// docs/history/i18n.md) can no longer be changed: data has appeared (chats /
    /// "self-model" / notes). Computed by the orchestrator (the screen has no access to
    /// chats/the DB).
    /// `mcp` — a snapshot of the MCP host (a dynamic tool catalog for profile
    /// toggles + server statuses for rows in the "Tools" section); MCP tools are not
    /// part of the static `tool_catalog()`. Empty while the servers haven't
    /// come up / are disabled.
    /// `secrets_present` — which secrets are stored **on this machine** (the
    /// "configured" status shown by every secret field: provider keys, the backup
    /// password, MCP environment values). The secrets themselves aren't included
    /// in the snapshot: `config.api_keys` is cleared on emit — UI doesn't carry
    /// them even as ciphertext, and the orchestrator restores them on the way back
    /// (`handle_update_config`). See `shared::secrets`,
    /// docs/research/api-key-storage.md.
    Settings {
        config: Box<AppConfig>,
        profiles: Vec<Profile>,
        language_locked: Vec<uuid::Uuid>,
        mcp: crate::features::tools::mcp::McpSnapshot,
        secrets_present: Vec<crate::shared::secrets::SecretKey>,
    },
    /// The outcome of an MCP import (`AppCommand::ImportMcpServers`) — a
    /// localized one-line summary, or the reason it failed. Shown as the import
    /// row's value in settings, where the user is standing.
    McpImportResult(String),
    /// The role names to show in the feed — the active chat's profile
    /// `character_names` (spec §5.1). Sent on chat activation and whenever the
    /// profile is edited, so a name change applies to the open chat immediately.
    /// An empty field means "not set": the feed keeps its localized header.
    CharacterNames(CharacterNames),
    /// The active chat changed — UI rebuilds the feed from its messages and loads
    /// the saved draft into the input box (`draft`; empty for a new chat).
    ChatActivated {
        id: Uuid,
        title: String,
        messages: Vec<Message>,
        draft: String,
        /// The chat's stored collapse state for the feed's foldable blocks
        /// ("thoughts"/tool calls) — the counterpart of `draft` for the view
        /// (spec §11.3).
        feed_view: FeedView,
        /// Where the feed stands once it is rebuilt
        /// (docs/research/feed-landing.md §3.2): the tail for an ordinary
        /// opening; a message with the query highlighted inside it for a search
        /// hit (`AppCommand::OpenChatAt`); the first row, a message shown
        /// without moving the view, or a place read earlier for the routes that
        /// ask for one. Only a jump highlights anything.
        landing: FeedLanding,
        /// The rolling summary and the id of the first message still sent
        /// verbatim, when this chat has been compacted **and** the feature is on
        /// — what the feed needs to draw the boundary (spec §6.7). `None` when
        /// there is no summary or the master switch is off, so turning the
        /// switch off also removes the divider.
        compaction: Option<(Uuid, String)>,
        /// `Some` when the activated "chat" is a **sub-agent transcript** inside
        /// another chat (spec §9.3.2, §11.2): the screen opens it read-only,
        /// with the persona as a system bubble at the top. `None` for a chat.
        child: Option<ChildView>,
        /// The generation in flight **on this conversation** — the running
        /// turn's chat, or the sub-agent transcript that turn is inside
        /// (docs/history/subagent-live.md §3.4–§3.5, §8): which turn (the
        /// chip's guard), which stream this feed accepts, and the text of the
        /// round in progress. `None` otherwise.
        live_turn: Option<Box<LiveTurn>>,
    },
    /// What the commands of a family may name in `chat` — the answer to
    /// [`AppCommand::CommandValues`]. An answer about a chat that is no longer open is
    /// dropped by the screen.
    CommandValues {
        chat: Uuid,
        answer: crate::features::command_values::Answer,
    },
    /// What a folder has for a command — the answer to [`AppCommand::ReadFolder`], dropped
    /// by the screen when the path being typed is no longer in that folder.
    FolderRead {
        command: &'static crate::features::command_catalog::Row,
        folder: String,
        found: std::sync::Arc<crate::features::command_paths::Found>,
    },
    /// The open conversation's branches (docs/research/chat-branches.md
    /// §3.7): the marks its bubbles carry and its parked tails. Sent with
    /// every activation, after `ChatActivated` — a chat with none and a
    /// transcript send an empty one, so the previous chat's do not linger.
    Branches(Box<crate::entities::chat_branch::BranchView>),
    /// A running sub-agent transcript filed a round while it is the open
    /// conversation (docs/subagent-live.md §3.4): the messages to append to
    /// the feed. Guarded by `id` — a round for another conversation is dropped.
    TranscriptGrew { id: Uuid, messages: Vec<Message> },
    /// A running dialogue starts its next line while its transcript is the
    /// open conversation (spec §9.13): the side the coming stream belongs to,
    /// under the transcript's stream id — so participant `b`'s tokens draw in
    /// a `User` bubble, not the assistant's.
    TranscriptLine {
        generation_id: Uuid,
        role: MessageRole,
    },
    /// A running dialogue **edited** its open transcript — the director
    /// discarded or rewrote a line (spec §9.13) — so appending cannot express
    /// it: the feed is rebuilt from this full replacement. Guarded by `id`.
    TranscriptReset { id: Uuid, messages: Vec<Message> },
    /// The user's message was accepted (an echo for the feed). `id` — the
    /// stored message's, so the echo is the message from its first frame: a
    /// command that names a message by its number acts on the id its bubble
    /// carries (`/fork N`, docs/research/chat-branches.md §3.6), and an echo
    /// without one could not be forked at until the chat was opened again.
    /// `None` only where no message is stored behind the echo — the demo reel.
    UserMessage { text: String, id: Option<Uuid> },
    /// Restore text into the input box (after deleting the last exchange). A non-empty
    /// existing input isn't overwritten — the text is prepended to it (UI), with a
    /// separating space when neither boundary has its own.
    RestoreInput(String),
    /// Open the input box's editing mode in the chat `chat` on `target`
    /// (docs/research/message-edit.md §3.2–§3.4): the answer to
    /// [`AppCommand::EditOpen`], and to an [`AppCommand::EditMessage`] the
    /// orchestrator could not take at that moment — then `target.text` is
    /// what the person wrote, so a race with a turn loses none of it. The
    /// screen opens the mode only while `chat` is the open one.
    OpenEdit {
        chat: Uuid,
        target: crate::entities::chat_edit::EditTarget,
    },
    /// The engine said what model it is running, or stopped being able to say.
    ///
    /// Only the **discovered** name travels: the screen already holds the
    /// configuration and prefers it, so this value never has two meanings.
    /// `None` — the engine cannot say, or was just replaced and has not been
    /// asked yet; the caption then falls back to showing nothing, exactly as it
    /// did before the engine was ever asked. See
    /// docs/research/external-model-name.md §4.
    EngineModel(Option<String>),
    /// How many requests the engine serves at once, when it said (`total_slots`
    /// of a `llama-server`'s `/props`): a hint next to the `sessions` field of
    /// the settings screen, never a value written into it (spec §11.6). `None`
    /// — it cannot say, or the engine was just replaced.
    EngineSlots(Option<u32>),
    /// The provider's model catalogue, for the row that asked
    /// ([`AppCommand::ListModels`]), already narrowed to what that slot can use
    /// ([`for_slot`](crate::shared::api::catalogue::for_slot)).
    ///
    /// `Err` is never a reason to change the row: it stays the text field it has
    /// always been and says this much (N5 of the research). An `Ok` that is
    /// **empty** is an answer too — Anthropic publishes no embedding model, and
    /// a router with nothing loaded lists nothing.
    ModelCatalogue {
        slot: crate::shared::api::catalogue::ModelSlot,
        models: crate::shared::api::catalogue::CatalogueAnswer,
    },
    /// Local servers that answered, as the *Local servers* list's rows — at the
    /// start of a chat with no engine configured, or for `/local`
    /// (docs/research/local-servers.md §4, stage 2). Never empty: nothing found
    /// is silence at the start and a note for the command.
    LocalServers(Vec<crate::shared::api::local_servers::LocalOffer>),
    /// The sampling fields the **endpoint's catalogue** publishes for the
    /// configured model, when it publishes any (spec §8,
    /// [docs/history/gateway-capabilities.md](../../docs/history/gateway-capabilities.md)).
    /// `None` — it said nothing, which is every local server and every cloud, and
    /// nothing narrows. Discovered once per applied engine and pushed like
    /// [`AppEvent::EngineSlots`]: the UI is told, it never asks.
    EngineSamplingFields(Option<std::sync::Arc<[String]>>),
    /// The assistant's reply generation has started. `model` — the model the
    /// turn is going to, so the live bubble's header can name it right away
    /// (`interface.show_model_name`, spec §11.3); the very same value the
    /// finished message records in its metadata snapshot, so the header does
    /// not change when the turn ends. `None` — the mode names no model
    /// (a managed server with no GGUF path yet).
    GenerationStarted {
        generation_id: Uuid,
        model: Option<String>,
        /// The turn **continues** the trailing assistant message in place
        /// (`/continue`, spec §6.4): the feed re-opens the last assistant
        /// bubble for streaming instead of pushing a fresh one, and appends
        /// with no separator — the seam is the model's own.
        continuation: bool,
        /// The app started the turn on a notice — a background run's result,
        /// a follow-up come due — and nobody pressed anything
        /// (`GenSpawn::woken`). Its bubble scrolls into view only if the feed
        /// was following its tail: a reader elsewhere in the conversation is
        /// not sent to its end by a turn they did not ask for
        /// (docs/research/feed-landing.md §3.6).
        woken: bool,
    },
    /// A delta of the reply's main text.
    Chunk { generation_id: Uuid, text: String },
    /// A delta of "thoughts" (CoT).
    Thoughts { generation_id: Uuid, text: String },
    /// The current generation's live token counter. `completion` — reply tokens
    /// generated so far (accumulated across agentic-loop rounds); `context` — tokens
    /// in the prompt (the whole conversation); `None` leaves the previous value
    /// untouched. `context_exact` — whether this number is exact, from the server's
    /// `usage` (otherwise a client-side estimate, UI marks it with `~`). `reasoning` —
    /// "thoughts" tokens (included in `completion`); `None` leaves the previous value
    /// untouched (known only from `usage`, not from the stream). `cached` — how
    /// much of `context` the provider read from its cache: it describes the same
    /// request as `context`, so it is replaced whenever `context` is and ignored
    /// when `context` is `None`; `None` with a `context` — no cache figure for that
    /// request (an estimate, or a server that does not report).
    /// UI shows "conversation + reply" in the status bar, see spec §11.1.
    TokenUsage {
        generation_id: Uuid,
        completion: u64,
        context: Option<u64>,
        context_exact: bool,
        reasoning: Option<u32>,
        cached: Option<u32>,
    },
    /// The agentic loop is holding a **dangerous** tool call and asking the user
    /// whether to run it (`tools.confirm_dangerous`, spec §9.8). The turn is
    /// parked until an [`AppCommand::ConfirmTool`] carrying the same
    /// `generation_id` comes back, or until the turn is cancelled.
    ToolConfirmRequest {
        generation_id: Uuid,
        /// The call's id — echoed back so a reply cannot answer the wrong call
        /// when the model made several in one round.
        call_id: String,
        name: String,
        arguments: String,
        /// For a `python_exec` call: the chat's files it would copy into the sandbox,
        /// already resolved, and whether the sandbox has the network
        /// (docs/history/sandbox-file-exchange.md §12 T6). The popup's compact view of the
        /// arguments drops arrays, so without this the argument that decides what leaves
        /// the chat would not be shown at all. `None` for every other tool.
        inputs: Option<crate::features::chat_inputs::ConfirmInputs>,
    },
    /// A tool call is about to execute (spec §11.3): the feed draws its card
    /// at once, marked *running*, so a long call — a sub-agent run, a build, a
    /// `python_exec` — is visible where it happens rather than only as a
    /// status-bar chip, and the turn never looks idle (docs/lessons.md §4).
    /// [`AppEvent::ToolCall`] with the same `call_id` completes the card.
    ToolCallStarted {
        generation_id: Uuid,
        call_id: String,
        name: String,
        arguments: String,
    },
    /// A tool was called and executed (for the tool block in the feed). See spec §6.3,
    /// §11.3. Completes the card [`AppEvent::ToolCallStarted`] opened for the
    /// same `call_id`, or adds one when none was opened.
    ToolCall {
        generation_id: Uuid,
        call_id: String,
        name: String,
        arguments: String,
        result: String,
        /// How many images the call returned (spec §9.10). A count, not the pixels: the
        /// feed shows a chip, and megabytes of base64 have no business travelling to a
        /// widget that renders one line.
        images: usize,
    },
    /// The assistant decided to write **another** message (the tool
    /// `send_followup_message`): UI finishes the current bubble and starts a new one,
    /// which will receive the next round's text. See spec §9.3.
    AssistantContinue { generation_id: Uuid },
    /// The assistant decided to **rewrite** the current message (the tool
    /// `rewrite_current_message`): UI discards the already-accumulated text of the
    /// current bubble; the rewritten reply will go into it. See spec §9.3.
    AssistantRewrite { generation_id: Uuid },
    /// A turn's rows as they landed in the chat — a `/continue`'s resumed
    /// message first, with its new round folded in. The feed streamed them
    /// without the stored messages' ids; the chat screen gives the bubbles
    /// that showed the turn their ids and their cards' keys, so the reply just
    /// written folds by a click like one opened from the list
    /// (docs/research/block-fold-and-partial-copy.md §3.2).
    TurnLanded {
        chat_id: Uuid,
        messages: Vec<crate::entities::message::Message>,
    },
    /// Generation finished.
    Finished {
        generation_id: Uuid,
        reason: FinishReason,
        /// `/continue` would resume what this turn left behind — the mode
        /// supports continuation and an interrupted tail exists — so the
        /// feed's interruption notes may name the command (fork F9; a note
        /// naming a command that would refuse is the project's oldest defect,
        /// docs/lessons.md §4).
        continuable: bool,
    },
    /// Impersonation started: UI hides the input box and shows a streaming preview
    /// of the reply (pre-filled with the already-typed text). See spec §11.8.
    ImpersonationStarted { generation_id: Uuid },
    /// A text delta of the impersonated reply (into the preview).
    ImpersonationChunk { generation_id: Uuid, text: String },
    /// Impersonation finished. On `Stop`/`Length` UI inserts the accumulated text into
    /// the input box; on `Cancelled`/`Error` — discards it (the input box is unchanged).
    ImpersonationFinished {
        generation_id: Uuid,
        reason: FinishReason,
    },
    /// Progress of background file indexing into RAG (the `/rag add` command). See
    /// spec §9.3.
    RagProgress(RagProgress),
    /// Outcome of a `/file` command (attached/removed/list/error) — a note in the
    /// feed. See docs/file-attachments.md.
    FileProgress(FileProgress),
    /// What the assistant changed in the active chat's project, for the changes
    /// screen (spec §9.12). Built off the runtime by the orchestrator; the
    /// screen is a pure projection of it.
    WorkspaceChanges(Box<crate::features::workspace_diff::ChangeSet>),
    /// Outcome of a `/project` command (attached/detached/status/error) — a note
    /// in the feed. See docs/history/code-workspace.md, spec §9.12.
    ProjectProgress(crate::features::project_command::ProjectProgress),
    /// The active chat's attachment cards — for the status-bar chip (attachments
    /// cost tokens on every turn, so their presence has to be visible). Sent on
    /// chat activation and after every attach/remove, like `CharacterNames`.
    /// Cards only: the text itself never travels through the event channel.
    Attachments(Vec<AttachmentInfo>),
    /// Outcome of an `/image` command (staged/unstaged/list/error) — a note in the feed.
    /// See spec §9.10.
    ImageProgress(ImageProgress),
    /// The images staged for the next message — for the status-bar chip. Sent on chat
    /// activation, after every attach/remove, and when a turn consumes the staged set
    /// (then empty). Cards only: the payload never travels through the event channel.
    StagedImages(Vec<ImageInfo>),
    /// A snapshot of the active profile's "self-model" (a reply to `RequestSelfModel`)
    /// for the viewer screen (`F3`). `model: None` — the model hasn't been created
    /// yet. `Box` — a large type, don't bloat the enum. See
    /// docs/history/self-model-mvp.md.
    ///
    /// `names` are that **profile's** role names: the screen heads its two halves
    /// with the assistant's and the user's name (spec §17.7). They come from the
    /// profile rather than from the active chat, whose names a subagent
    /// transcript re-labels for the run (`Orchestrator::names_of`) — the
    /// self-model belongs to the profile, not to a run.
    SelfModelView {
        model: Box<Option<crate::entities::self_model::SelfModel>>,
        names: CharacterNames,
    },
    /// The active profile's self-model history (a reply to
    /// `RequestSelfModelHistory`, spec §17.9): every version, oldest first,
    /// with what the history view needs to say who wrote it. `Box` — a large
    /// type, don't bloat the enum.
    SelfModelHistory(Box<crate::entities::self_model_history::SelfModelHistoryView>),
    /// The notes screen's snapshot (a reply to `RequestNotes` and to each
    /// `EditNote`, spec §11.11). `Box` — a large type, don't bloat the enum.
    NotesView(Box<crate::entities::note::NotesView>),
    /// The "self-model" changed (via background reflection or turn tools) — a signal
    /// **with no snapshot**. If the `F3` screen is open, UI re-requests a fresh snapshot
    /// (`RequestSelfModel`); ignored when the screen is closed. See stage 5 of the
    /// refinements.
    SelfModelChanged,
    /// Whether speech (synthesis/playback) is active — for the quiet "♪ speaking" chip
    /// in the status bar. `true` when the task starts, `false` on its completion/
    /// cancellation. See spec §11.9.
    TtsActive(bool),
    /// Background task activity (auto-reflection/consolidation) for the quiet indicator
    /// in the status bar: `active=true` at the start, `false` on completion. See stage 5.
    BackgroundTask { kind: BackgroundKind, active: bool },
    /// How many sub-agent runs are out in the **background** right now
    /// (spec §9.3.2) — a quiet status-bar indicator with the count; `0`
    /// clears it.
    BackgroundRuns { out: u32 },
    /// The tasks screen's rows (spec §11.10): every run in flight or landed,
    /// and the app's own silent tasks. Sent in reply to
    /// [`AppCommand::RequestTasks`] and, unasked, whenever the rows change —
    /// a run starts, files a round, moves to a tool, ends or lands, a silent
    /// task begins or finishes, the chat list changes. The runtime refreshes
    /// an **open** tasks screen from it and never opens one on it: the
    /// screen opens on the key, and an unasked snapshot must not steal the
    /// screen the user is reading. `Box` — a large type, don't bloat the enum.
    TaskList(Box<TaskList>),
    /// Where a sub-agent run stands (spec §9.3.2): a quiet status-bar chip
    /// while the parent's turn is inside `call_subagent`, whose own stream is
    /// muted — without it the bar would read "generating" for minutes with
    /// nothing moving (docs/lessons.md §4). `None` — the run ended (the
    /// parent's turn goes on). Carries `generation_id` like every streaming
    /// event, so a cancelled turn's chip cannot linger.
    SubagentProgress {
        generation_id: Uuid,
        /// Which run the report is about: several can run at once (spec
        /// §9.3.2), and the screen keeps one line per running run, clearing
        /// the one whose `None` arrives.
        run: Uuid,
        progress: Option<SubagentProgress>,
    },
    /// A transient provider failure is being retried; the next attempt starts in
    /// `delay_secs`.
    ///
    /// Shown as a quiet, transient status-bar chip rather than a feed note: a note
    /// per attempt would be noise, while saying nothing for up to half a minute is
    /// the door left open (docs/lessons.md §4). Cleared by the next chunk or by
    /// `Finished`. Carries `generation_id` so a chip from a turn the user has since
    /// cancelled cannot linger (spec §4.4).
    Retrying {
        generation_id: Uuid,
        attempt: u32,
        max: u32,
        delay_secs: u64,
    },
    /// An error (for showing in UI).
    Error(String),
    /// A plain informational note in the feed — the counterpart of [`AppEvent::Error`]
    /// for an outcome that is not a failure ("nothing to compress yet"). Rendered
    /// with `push_note`, not `push_error`.
    Notice(String),
    /// A compaction finished: the chat's older messages are now represented in the
    /// request by a rolling summary (spec §6.7). Carries what the feed needs to
    /// draw the boundary — `boundary` is the id of the first message still sent
    /// verbatim — plus `folded`, how many messages the summary now covers, for the
    /// confirmation note. `chat.messages` is unchanged, so the feed keeps showing
    /// everything; only a divider appears.
    Compacted {
        chat_id: Uuid,
        boundary: Uuid,
        summary: String,
        folded: usize,
    },
}
