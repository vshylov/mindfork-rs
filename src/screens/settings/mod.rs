//! The settings screen (an FSD "page"): sections, navigation, and field editing.
//! Entered via `Ctrl+P` from chat. See spec §11.6.
//!
//! Like [`super::chat::ChatScreen`], the screen doesn't know about `app`/channels: on
//! an edit it returns a [`SettingsIntent`], which `app` translates into an `AppCommand`
//! (`UpdateConfig`/`UpdateProfile`/`CreateProfile`/`DeleteProfile`). Edits are
//! applied **immediately on commit** of the field (the orchestrator is the sole writer
//! and restarts the server on a model change). Works on its own working copy of
//! `AppConfig`/profiles, updated by the same edits.

use std::collections::HashMap;

use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Flex, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, Paragraph};
use uuid::Uuid;

use crate::entities::profile::Profile;
use crate::entities::sampling::{ReasoningEffort, SamplingConfig, Verbosity};
use crate::features::profiles::ProfileEdit;
use crate::features::tools::meta::{ToolGate, ToolInfo};
use crate::shared::config::{
    AppConfig, AutoTitleMode, CloudProvider, CloudSettings, FlashAttn, ImageGenProvider,
    ImpersonationMode, ManagedSettings, McpServerConfig, MediaResolution, NoteOrder, PythonMode,
    SecretSlot, ServerMode, SpecType, StoryWriterMode, SttMode, Theme, ThemeMode, TtsCloudSettings,
    TtsMode, VideoProvider,
};
use crate::shared::embed_prefix::EmbedConvention;
use crate::shared::i18n::Locale;
use crate::shared::keys;
use crate::shared::mcp::valid_server_id as valid_mcp_server_id;
use crate::shared::notify::NotifyEscape;
use crate::shared::osc52::Osc52Mode;
use crate::shared::secrets::SecretKey;
use crate::shared::server::{ServerStatus, ServerStatuses};
use crate::shared::theme::{FULL_THEMES, Palette};
use crate::shared::ui::{
    ListScroll, MinSize, dim_background, mark_selected, render_scrollbar, screen_chrome,
};
use crate::widgets::help_dialog::{HelpContext, HelpSection};
use crate::widgets::input_box::{InputBox, RenderOpts};

/// The settings screen's "Shortcuts" section (`F1`): one row per key the
/// handler in `apply.rs` matches — a new arm gets a row here (AGENTS.md §3).
/// The app layer composes the dialog's tab from the screens' sections
/// (docs/history/help-hotkeys-context.md §6).
pub(crate) static HELP_SECTION: HelpSection = HelpSection {
    title: "ui.help.sec.settings",
    context: Some(HelpContext::Settings),
    // The groups: moving through sections and fields · the tools over them
    // (search, undo, the two list sections' CRUD).
    rows: &[
        ("Tab / Shift+Tab", "ui.help.set_sections"),
        ("↑/↓", "ui.help.set_rows"),
        ("Enter", "ui.help.set_enter"),
        ("Tab", "ui.help.set_path"),
        ("←/→", "ui.help.set_cycle"),
        ("Space", "ui.help.set_toggle"),
        ("Del", "ui.help.set_reset"),
        ("Esc", "ui.help.set_back"),
        ("/", "ui.help.set_search"),
        ("Ctrl+Z / Ctrl+Y", "ui.help.set_undo"),
        ("Ctrl+R", "ui.help.set_refresh_models"),
        ("PageUp/PageDown", "ui.help.set_review_scroll"),
        ("Ctrl+N", "ui.help.set_new"),
        ("Ctrl+D", "ui.help.set_delete"),
    ],
    openers: &["/"],
};

/// The intent that `app` executes (translates into an `AppCommand`).
#[derive(Debug, Clone, PartialEq)]
pub enum SettingsIntent {
    /// Close the settings screen (return to chat).
    Close,
    /// Put this text on the clipboard: `Ctrl+C`/`Ctrl+X` in the field editor,
    /// the field search or the model filter
    /// (docs/research/mouse-always-captured.md §5.8).
    CopyText(String),
    /// Quit the app (`Ctrl+Q`/`F10`).
    Quit,
    /// Save the configuration (an edit to any section except profiles).
    SaveConfig(Box<AppConfig>),
    /// Save profile edits.
    SaveProfile { id: Uuid, edit: Box<ProfileEdit> },
    /// Create a new profile.
    CreateProfile {
        name: String,
        system_message: String,
    },
    /// Delete a profile.
    DeleteProfile(Uuid),
    /// Confirm a changed MCP-server tool catalog (TOFU): `Enter` in the review
    /// window a server row with held tools opens. `hash` names the catalog the
    /// window showed. See spec §9.6, docs/research/mcp-2026.md §9 (S3b).
    ConfirmMcpCatalog { server: String, hash: String },
    /// Reconnect an MCP server (Enter on a server row that has nothing to
    /// confirm). The only way back for a server that exhausted its restart
    /// budget: a settings edit no longer helps, since an identical config is
    /// not re-applied (`McpManager::is_current`). See spec §9.6.
    ReconnectMcpServer(String),
    /// A secret was entered/cleared (empty value — delete it): a cloud-provider
    /// API key, the backup password, an MCP server's environment value. Travels
    /// apart from the config on purpose — the orchestrator encrypts it with the
    /// machine key and the screen never holds it. See `shared::secrets`,
    /// docs/research/api-key-storage.md.
    SetSecret {
        key: crate::shared::secrets::SecretKey,
        value: String,
    },
    /// Import MCP servers from an ecosystem `mcpServers` JSON file (the argument
    /// is the path). The orchestrator reads and parses it: such a file carries
    /// literal secrets, which must not travel through `screens`. See
    /// docs/history/mcp-server-editor.md §9.
    ImportMcpServers(String),
    /// Ask the provider for the models this slot could use — the answer comes
    /// back as `AppEvent::ModelCatalogue`. Sent when the user opens the picker
    /// and when they refresh it, never on its own (fork F4 of
    /// docs/research/model-picker.md).
    ListModels(crate::shared::api::catalogue::ModelSlot),
}

/// Settings sections (the left menu). See spec §11.6.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    Model,
    Sampling,
    Tools,
    Plugins,
    Memory,
    Data,
    Profiles,
    Interface,
}

const SECTIONS: [Section; 8] = [
    Section::Model,
    Section::Sampling,
    Section::Tools,
    Section::Plugins,
    Section::Memory,
    Section::Data,
    Section::Profiles,
    Section::Interface,
];

/// The "Assistant" / "Impersonation" subsection inside the Sampling/Profiles sections.
/// See spec §11.8. Shown as a tab strip above the section's fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Subsection {
    Assistant,
    Impersonation,
}

/// i18n keys for [`Subsection`] tab labels (order = discriminants).
const SUB_TAB_KEYS: [&str; 2] = ["ui.settings.tab.assistant", "ui.settings.tab.impersonation"];

impl Subsection {
    fn label(self, loc: &Locale) -> String {
        loc.t(SUB_TAB_KEYS[self as usize]).to_string()
    }

    fn toggled(self) -> Self {
        match self {
            Subsection::Assistant => Subsection::Impersonation,
            Subsection::Impersonation => Subsection::Assistant,
        }
    }

    /// All variants (for enumerating fields of all subsections during search).
    const ALL: [Subsection; 2] = [Subsection::Assistant, Subsection::Impersonation];

    fn from_index(i: usize) -> Self {
        Self::ALL.get(i).copied().unwrap_or(Subsection::Assistant)
    }
}

/// The "Model/server" section's subsection: the app's three servers (mirroring the
/// status bar's chat/imp/emb chips) — assistant, impersonation, embeddings. Shown as a
/// tab strip above the fields. See spec §11.6.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModelTab {
    Assistant,
    Impersonation,
    Embeddings,
    /// Speech (TTS) — an independent slot: Anthropic has no TTS at all, so the
    /// provider is chosen separately from the chat engine. See spec §11.9.
    Tts,
    /// Speech recognition — what hears a voice note from the messenger, a slot
    /// of its own like speech (ADR 0013, stage C; spec §11.13).
    Stt,
}

/// i18n keys for [`ModelTab`] tab labels (order = discriminants).
const MODEL_TAB_KEYS: [&str; 5] = [
    "ui.settings.tab.assistant",
    "ui.settings.tab.impersonation",
    "ui.settings.tab.embeddings",
    "ui.settings.tab.tts",
    "ui.settings.tab.stt",
];

impl ModelTab {
    fn label(self, loc: &Locale) -> String {
        loc.t(MODEL_TAB_KEYS[self as usize]).to_string()
    }

    /// All variants (for enumerating fields of all subsections during search).
    const ALL: [ModelTab; 5] = [
        ModelTab::Assistant,
        ModelTab::Impersonation,
        ModelTab::Embeddings,
        ModelTab::Tts,
        ModelTab::Stt,
    ];

    /// Cyclically shifts the tab (←/→ across the tab strip).
    fn cycle(self, dir: i32) -> Self {
        let idx = self as i32;
        let n = Self::ALL.len() as i32;
        Self::ALL[(((idx + dir) % n + n) % n) as usize]
    }

    fn from_index(i: usize) -> Self {
        Self::ALL.get(i).copied().unwrap_or(ModelTab::Assistant)
    }
}

impl Section {
    fn title(self, loc: &'static Locale) -> &'static str {
        loc.t(match self {
            Section::Model => "ui.settings.section.model",
            Section::Sampling => "ui.settings.section.sampling",
            Section::Tools => "ui.settings.section.tools",
            Section::Plugins => "ui.settings.section.plugins",
            Section::Memory => "ui.settings.section.memory",
            Section::Data => "ui.settings.section.data",
            Section::Profiles => "ui.settings.section.profiles",
            Section::Interface => "ui.settings.section.interface",
        })
    }
}

/// The numeric kind of an editable field (for validating input without closing the editor).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NumKind {
    Int,
    Float,
}

/// A sampling parameter. Addresses a specific [`SamplingConfig`] field within a
/// subsection; the subsection itself ("Assistant"/"Impersonation") is encoded by
/// the [`FieldId::S`]/[`FieldId::IS`] constructor. Numeric parameters are
/// edited as text, `Thinking`/`Reasoning` — as a cyclic choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SamplingParam {
    Temp,
    DynatempRange,
    DynatempExp,
    TopK,
    TopP,
    MinP,
    TopNSigma,
    TypicalP,
    AdaptiveTarget,
    AdaptiveDecay,
    FreqPen,
    PresPen,
    RepeatPenalty,
    RepeatLastN,
    DryMultiplier,
    DryBase,
    DryAllowedLength,
    DryPenaltyLastN,
    DrySeqBreakers,
    XtcProbability,
    XtcThreshold,
    Mirostat,
    MirostatTau,
    MirostatEta,
    MaxTokens,
    Seed,
    Samplers,
    Thinking,
    Reasoning,
    Verbosity,
}

/// The order of sampling parameters in the section (stable = render order).
/// Grouped by meaning: parameters of one group run consecutively, so the group
/// header ([`SamplingParam::group`]) is drawn once before the series in the UI.
const SAMPLING_PARAMS: &[SamplingParam] = {
    use SamplingParam::*;
    &[
        // Basics
        Temp,
        TopK,
        TopP,
        MaxTokens,
        Seed,
        // Dynamic temperature
        DynatempRange,
        DynatempExp,
        // Diversity
        MinP,
        TopNSigma,
        TypicalP,
        AdaptiveTarget,
        AdaptiveDecay,
        XtcProbability,
        XtcThreshold,
        // Repeat penalties
        FreqPen,
        PresPen,
        RepeatPenalty,
        RepeatLastN,
        // DRY (anti-repeat)
        DryMultiplier,
        DryBase,
        DryAllowedLength,
        DryPenaltyLastN,
        DrySeqBreakers,
        // Mirostat
        Mirostat,
        MirostatTau,
        MirostatEta,
        // Sampler order
        Samplers,
        // Reasoning
        Thinking,
        Reasoning,
        Verbosity,
    ]
};

impl SamplingParam {
    /// The `SamplingConfig` JSON field name (ASCII). For most parameters matches
    /// the UI label; used both for cross-checking against the provider's set and as
    /// the "untranslated" label ([`SamplingParam::label`]).
    fn json_name(self) -> &'static str {
        use SamplingParam::*;
        match self {
            Temp => "temperature",
            DynatempRange => "dynatemp_range",
            DynatempExp => "dynatemp_exponent",
            TopK => "top_k",
            TopP => "top_p",
            MinP => "min_p",
            TopNSigma => "top_n_sigma",
            TypicalP => "typical_p",
            AdaptiveTarget => "adaptive_target",
            AdaptiveDecay => "adaptive_decay",
            FreqPen => "frequency_penalty",
            PresPen => "presence_penalty",
            RepeatPenalty => "repeat_penalty",
            RepeatLastN => "repeat_last_n",
            DryMultiplier => "dry_multiplier",
            DryBase => "dry_base",
            DryAllowedLength => "dry_allowed_length",
            DryPenaltyLastN => "dry_penalty_last_n",
            DrySeqBreakers => "dry_sequence_breakers",
            XtcProbability => "xtc_probability",
            XtcThreshold => "xtc_threshold",
            Mirostat => "mirostat",
            MirostatTau => "mirostat_tau",
            MirostatEta => "mirostat_eta",
            MaxTokens => "max_tokens",
            Seed => "seed",
            Samplers => "samplers",
            Thinking => "thinking",
            Reasoning => "reasoning_effort",
            Verbosity => "verbosity",
        }
    }

    /// The field's UI label. Most parameters are labeled with the ASCII JSON-field
    /// name (not translated); only "Temperature" and "Thoughts (thinking)" are translated.
    fn label(self, loc: &'static Locale) -> &'static str {
        use SamplingParam::*;
        match self {
            Temp => loc.t("ui.settings.sampling.temp"),
            Thinking => loc.t("ui.settings.sampling.thinking"),
            _ => self.json_name(),
        }
    }

    /// The `SamplingConfig` JSON field name (for cross-checking against the set the
    /// provider accepts).
    fn field_name(self) -> &'static str {
        self.json_name()
    }

    /// The parameter's numeric kind for editor validation (`None` — not a number: lists/
    /// the `Thinking`/`Reasoning` choice).
    fn num_kind(self) -> Option<NumKind> {
        use SamplingParam::*;
        match self {
            // Integers.
            TopK | RepeatLastN | DryAllowedLength | DryPenaltyLastN | Mirostat | MaxTokens
            | Seed => Some(NumKind::Int),
            // Lists/choice — not a number.
            DrySeqBreakers | Samplers | Thinking | Reasoning | Verbosity => None,
            // The rest — floats.
            _ => Some(NumKind::Float),
        }
    }

    /// The parameter's semantic group (the group header in the "Sampling" section).
    fn group(self, loc: &'static Locale) -> &'static str {
        use SamplingParam::*;
        match self {
            Temp | TopK | TopP | MaxTokens | Seed => loc.t("ui.settings.sampling.group.basic"),
            DynatempRange | DynatempExp => loc.t("ui.settings.sampling.group.dynatemp"),
            MinP | TopNSigma | TypicalP | AdaptiveTarget | AdaptiveDecay | XtcProbability
            | XtcThreshold => loc.t("ui.settings.sampling.group.diversity"),
            FreqPen | PresPen | RepeatPenalty | RepeatLastN => {
                loc.t("ui.settings.sampling.group.penalty")
            }
            DryMultiplier | DryBase | DryAllowedLength | DryPenaltyLastN | DrySeqBreakers => {
                loc.t("ui.settings.sampling.group.dry")
            }
            Mirostat | MirostatTau | MirostatEta => "Mirostat",
            Samplers => loc.t("ui.settings.sampling.group.samplers"),
            Thinking | Reasoning | Verbosity => loc.t("ui.settings.sampling.group.reasoning"),
        }
    }

    /// The description hint (shown under the field when focused). `None` — no hint.
    fn description(self, loc: &'static Locale) -> Option<&'static str> {
        use SamplingParam::*;
        Some(loc.t(match self {
            Temp => "ui.settings.sampling.desc.temp",
            TopK => "ui.settings.sampling.desc.topk",
            TopP => "ui.settings.sampling.desc.topp",
            FreqPen => "ui.settings.sampling.desc.freqpen",
            PresPen => "ui.settings.sampling.desc.prespen",
            DynatempRange => "ui.settings.sampling.desc.dynatemp_range",
            DynatempExp => "ui.settings.sampling.desc.dynatemp_exp",
            AdaptiveTarget => "ui.settings.sampling.desc.adaptive_target",
            AdaptiveDecay => "ui.settings.sampling.desc.adaptive_decay",
            DrySeqBreakers => "ui.settings.sampling.desc.dry_seq_breakers",
            Samplers => "ui.settings.sampling.desc.samplers",
            MinP => "ui.settings.sampling.desc.minp",
            TopNSigma => "ui.settings.sampling.desc.top_n_sigma",
            TypicalP => "ui.settings.sampling.desc.typical_p",
            RepeatPenalty => "ui.settings.sampling.desc.repeat_penalty",
            RepeatLastN => "ui.settings.sampling.desc.repeat_last_n",
            DryMultiplier => "ui.settings.sampling.desc.dry_multiplier",
            DryBase => "ui.settings.sampling.desc.dry_base",
            DryAllowedLength => "ui.settings.sampling.desc.dry_allowed_length",
            DryPenaltyLastN => "ui.settings.sampling.desc.dry_penalty_last_n",
            XtcProbability => "ui.settings.sampling.desc.xtc_probability",
            XtcThreshold => "ui.settings.sampling.desc.xtc_threshold",
            Mirostat => "ui.settings.sampling.desc.mirostat",
            MirostatTau => "ui.settings.sampling.desc.mirostat_tau",
            MirostatEta => "ui.settings.sampling.desc.mirostat_eta",
            Seed => "ui.settings.sampling.desc.seed",
            MaxTokens => "ui.settings.sampling.desc.max_tokens",
            Thinking => "ui.settings.sampling.desc.thinking",
            Reasoning => "ui.settings.sampling.desc.reasoning",
            Verbosity => "ui.settings.sampling.desc.verbosity",
        }))
    }
}

/// An editable field's identifier (stable order = order within the section).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FieldId {
    // "Assistant"/"Impersonation" subsection selectors
    ModelSub,
    SamplingSub,
    ProfileSub,
    // Model/server — Assistant (llama-server)
    XMode,
    XUrl,
    XBinary,
    XModel,
    /// The multimodal projector (`--mmproj`) that gives the managed model its image
    /// encoder — next to the GGUF path, because it is the second half of the same
    /// download. See spec §9.10.
    XMmproj,
    /// The cloud/multi-model model's name (`model_name`).
    XModelName,
    /// The env-variable name holding the API key (cloud).
    XApiKeyEnv,
    /// The cloud provider's API key itself (entered in settings, stored
    /// encrypted with the machine key). The field's value is a **status** "configured/not
    /// set", not a secret; editing opens an empty masked editor.
    /// See `shared::secrets`, docs/research/api-key-storage.md.
    XApiKey,
    XNgl,
    XBatch,
    XCtx,
    XFlashAttn,
    XJinja,
    XNoMmap,
    XSpecType,
    XDraftModel,
    XDraftNgl,
    XDraftNMax,
    XDraftNMin,
    XHost,
    XPort,
    /// Raw `llama-server` arguments for the assistant's managed server
    /// (`engine.managed.extra_args`, spec §3.4) — edited as one command line.
    XExtraArgs,
    /// How many request streams may be open against the assistant engine at
    /// once (`sessions` of the active mode's section — managed, external or
    /// the cloud provider). Assistant only: the impersonation engine runs no
    /// sub-agents. See spec §11.6.
    XSessions,
    /// How many of a round's concurrent tool calls run at once
    /// (`concurrent_calls` of the active mode's section, spec §6.3;
    /// docs/research/concurrent-tools.md §4.4). Beside `XSessions`, routed
    /// the same way; assistant only, like it.
    XConcurrent,
    /// Whether requests to the OpenRouter gateway name the application
    /// (`openrouter.attribution`). **One** field under three tabs: it is the
    /// provider's, not a slot's, so every tab whose mode is the gateway shows
    /// the same switch (docs/research/openrouter-mode.md, fork F5).
    GatewayAttribution,
    // Model/server — Impersonation
    IxMode,
    IxUrl,
    IxBinary,
    IxModel,
    /// The impersonation engine's projector (see [`FieldId::XMmproj`]).
    IxMmproj,
    IxModelName,
    IxApiKeyEnv,
    /// The cloud API key for the impersonation engine (see [`FieldId::XApiKey`]).
    IxApiKey,
    IxNgl,
    IxBatch,
    IxCtx,
    IxFlashAttn,
    IxJinja,
    IxNoMmap,
    IxSpecType,
    IxDraftModel,
    IxDraftNgl,
    IxDraftNMax,
    IxDraftNMin,
    IxHost,
    IxPort,
    /// Raw `llama-server` arguments for the impersonation server.
    IxExtraArgs,
    // Inference
    MaxToolRounds,
    // Sampling — a field per parameter; the subsection is encoded by the constructor.
    // `S` — Assistant (`default_sampling`), `IS` — Impersonation
    // (`impersonation_sampling`).
    S(SamplingParam),
    IS(SamplingParam),
    // Tools
    TWeb,
    TWebFetch,
    TWebAllowPrivate,
    /// Which `web_search` backend to prefer (spec §9.3.1).
    TWebProvider,
    /// The Tavily API key, and the variable it may come from instead.
    TWebTavilyKey,
    TWebTavilyKeyEnv,
    TPython,
    TPythonMode,
    TPythonPath,
    TPythonNet,
    /// Show the model the images `python_exec` saved (`tools.python_images`,
    /// docs/history/sandbox-file-exchange.md §11 S8).
    TPythonImages,
    TPythonWasmTimeout,
    TPythonWasmMemory,
    /// The local interpreter's memory limit per process (`tools.python_local_memory_mb`).
    TPythonLocalMemory,
    /// Who watches a video: Gemini by Google's own API, or the OpenRouter
    /// gateway (`video.provider`, docs/research/openrouter-mode.md, fork F10).
    VideoProvider,
    /// The model that watches a video (`youtube_watch`), in the section of the
    /// provider chosen. See spec §9.3, docs/research/youtube-integration.md.
    VideoModel,
    /// Frame-sampling detail (`generationConfig.mediaResolution`).
    VideoResolution,
    /// Ceiling on a video's length, in minutes (`0` — no ceiling).
    VideoMaxMinutes,
    /// The **stored** key of the video provider (ADR 0008) — Gemini's, or the
    /// gateway's — entered here rather than only in the "Model" section: that
    /// section shows a key field only for a slot whose mode is that cloud, so
    /// with a local/OpenAI setup there was nowhere to put the key at all — while
    /// `youtube_watch` needs one whatever the chat engine is.
    VideoApiKey,
    /// Env-variable name with that provider's key — a fallback when no key is
    /// stored in settings. Each provider's section keeps its own.
    VideoApiKeyEnv,
    /// The picture slot's switch (`image_gen.enabled`, spec §9.15) — off by
    /// default: every picture is paid for (docs/history/image-generation.md F7).
    IgEnabled,
    /// Who draws (`image_gen.provider`).
    IgProvider,
    /// The chosen provider's picture model.
    IgModel,
    /// What the chosen provider's price is set by: OpenAI's quality, Gemini's
    /// and the gateway's size.
    IgQuality,
    /// Show the model the picture it drew (`image_gen.show_to_model`, F6).
    IgShow,
    /// Pictures one turn may draw (`image_gen.max_per_turn`; `0` — no ceiling).
    IgMaxPerTurn,
    /// The **stored** key of the picture provider (ADR 0008).
    IgApiKey,
    /// Env-variable name with that provider's key — each section keeps its own.
    IgApiKeyEnv,
    TFs,
    TFsRoot,
    /// The code workspace's command time limit (`workspace.command_timeout_secs`).
    WsTimeout,
    /// How much of a command's output reaches the model
    /// (`workspace.output_limit_chars`).
    WsOutput,
    /// Rounds one turn may spend inside the attached project
    /// (`workspace.max_rounds`; 0 — no limit). Its own number rather than a
    /// share of `max_tool_rounds`, because the `code_*` family is exempt from
    /// that one (spec §9.12).
    WsMaxRounds,
    /// The MCP host's master switch (`config.mcp.enabled`). Lives in the
    /// "Plugins" section together with the server inventory.
    TMcpEnabled,
    /// An MCP server's status row by index in the `mcp.servers` snapshot
    /// (read-only). Enter does what the row needs: confirms a changed catalog
    /// (TOFU) when one is pending, otherwise reconnects the server.
    TMcpServer(usize),
    // ---- the selected MCP server (an index into `config.mcp.servers`; user
    // data, so these are in `is_profile_field` — no `Del` reset, no `•` marker).
    /// The server selector; `Ctrl+N` creates, `Ctrl+D` deletes.
    McpSelect,
    /// Slug id — part of the tool names `mcp__<id>__*`; validated on commit.
    McpId,
    McpCommand,
    /// Launch arguments as a command line (shell-style quoting, see `parse_args`).
    McpArgs,
    /// `CHILD=SOURCE` pairs: the child's variable ← the **name** of a source
    /// variable in the app's environment. Also the *declaration* of the
    /// variables: a value stored on this machine ([`FieldId::McpEnvSecret`])
    /// wins over the named source, and either way `settings.json` holds no
    /// secret (ADR 0007 R8 as amended, docs/history/mcp-server-editor.md §9).
    McpEnv,
    /// The stored value of the n-th variable the selected server declares (the
    /// order of the `env` map). A secret: the row shows a status, never the
    /// value; editing goes out as [`SettingsIntent::SetSecret`]. Only for a
    /// variable declared **by name alone** — one that names a source has its
    /// answer already and gets [`FieldId::McpEnvSource`] instead.
    McpEnvSecret(usize),
    /// Read-only status of the n-th variable when it names a source: whether that
    /// OS variable is actually there. Without it one of the two routes is mute —
    /// the stored one shows "configured / not set" while a named source shows
    /// nothing at all, and the only symptom is the server not working
    /// (docs/history/mcp-server-editor.md §9.5c).
    McpEnvSource(usize),
    /// Import servers from an ecosystem `mcpServers` JSON file — the value
    /// entered is a **path**; the row shows the last import's outcome.
    McpImport,
    /// Whether the server starts. A server created in the UI starts **off**, so
    /// nothing is spawned while its command is still half-typed.
    McpEnabled,
    McpTimeout,
    McpMaxResult,
    TSubMaxTokens,
    TSubTimeout,
    /// How many of one reply's sub-agents run at once
    /// (`tools.subagent_parallel`, spec §9.3.2); 1 keeps them sequential.
    TSubParallel,
    /// Offer `start_subagent`, the background delegation
    /// (`tools.subagent_background`, spec §9.3.2).
    TSubBackground,
    /// Report a background run's result at once when its chat is open and
    /// idle (`tools.subagent_background_wake`).
    TSubBackgroundWake,
    /// How many background runs may be out at once
    /// (`tools.subagent_background_max`); 1 is the floor.
    TSubBackgroundMax,
    /// The whole-run time limit of a dialogue (`tools.dialogue_run_timeout_secs`,
    /// spec §9.13).
    TDialogueTimeout,
    /// How long a quit waits for the app's own background tasks to land
    /// (`tools.quit_settle_secs`; empty — until they do).
    TQuitSettle,
    /// Offer the story tools (`tools.story`, docs/history/fabula.md), off by default.
    TStory,
    /// Who writes a story's chapters (`tools.story_writer.mode`,
    /// docs/research/story-writer-model.md): the chat's model, or a cloud's.
    TStoryWriter,
    /// The model on the cloud chosen; each cloud keeps its own.
    TStoryWriterModel,
    /// The **stored** key of that cloud (ADR 0008), entered here for the reason
    /// [`FieldId::VideoApiKey`] is.
    TStoryWriterKey,
    /// The time limit of one story run, in seconds (`tools.story_run_timeout_secs`).
    TStoryTimeout,
    /// A chapter's token budget (`tools.story_budget_tokens`; 0 — none).
    TStoryBudgetTokens,
    /// A chapter's dollar budget where the provider reports cost
    /// (`tools.story_budget_usd`; empty — none).
    TStoryBudgetUsd,
    /// Ask before the agentic loop runs a tool marked dangerous
    /// (`tools.confirm_dangerous`, spec §9.8).
    TConfirmDangerous,
    /// Let an image returned by an MCP tool reach the model (`tools.mcp_images`,
    /// spec §9.10).
    TMcpImages,
    EMode,
    EUrl,
    EBinary,
    EModel,
    EModelName,
    EApiKeyEnv,
    /// The cloud API key for the embedding server (see [`FieldId::XApiKey`]).
    EApiKey,
    EPort,
    /// Raw `llama-server` arguments for the managed embedding server.
    EExtraArgs,
    /// How the embedding model expects its input to be marked
    /// (`query:`/`passage:` and relatives). Independent of the mode — a property
    /// of the model. See docs/research/embedding-input-prefixes.md.
    EConvention,
    // Speech (TTS, the "Speech" tab of the "Model" section). See spec §11.9.
    TtsMode,
    TtsModelName,
    TtsVoice,
    TtsUserVoice,
    TtsInstructions,
    TtsSpeed,
    /// The speech cloud provider's API key (shared with chat, ADR 0008).
    TtsApiKey,
    TtsApiKeyEnv,
    TtsUrl,
    TtsSpeakRoles,
    TtsStopOnSwitch,
    TtsStopOnGeneration,
    // Speech recognition (the "Recognition" tab of the "Model" section, ADR 0013
    // stage C).
    SttMode,
    SttModelName,
    /// The recognition provider's API key (a cloud's is shared with chat, ADR
    /// 0008; `external` has its own).
    SttApiKey,
    SttApiKeyEnv,
    SttUrl,
    SttLanguage,
    /// The backup password (section "Data"). A secret: the row shows a status,
    /// never the value; editing goes out as [`SettingsIntent::SetSecret`].
    /// See spec §12.3, docs/history/backup-password.md.
    BackupPassword,
    /// The level backups are packed at (`backup.compression`, 0–9): `mindfork
    /// backup` without `-c` and the copies the app makes itself. Spec §12.3,
    /// docs/research/backup-speed.md F2–F3.
    BackupCompression,
    /// How many threads pack and unpack a backup (`backup.threads`, 0 — every
    /// core; never more than the cores where it is used). Spec §12.3, F4.
    BackupThreads,
    // Conversation history compression (a rolling summary), spec §6.7 — the
    // "Context" group of the "Memory" section: about the current conversation,
    // ahead of the long-term memory groups that follow.
    /// Master switch for history compression (`compaction.enabled`).
    CompactEnabled,
    /// Length limit for the rolling summary, in words.
    CompactWords,
    /// How much of the conversation tail stays verbatim (estimated tokens).
    CompactTail,
    /// Share of the context window at which compression starts by itself (%).
    CompactThreshold,
    /// Explicit context window, in tokens, when the engine cannot be asked
    /// (`0` — resolve it: a managed server's `-c`, else the engine's own answer).
    CompactContext,
    /// Page size for `history_read`, in estimated tokens — how much of the
    /// compacted-away conversation one call returns.
    CompactPage,
    // RAG (knowledge-base chunking)
    RagTarget,
    RagOverlap,
    RagMax,
    // Chat file attachments (`/file attach`) — budgets in estimated tokens
    AttachMaxFile,
    AttachMaxTotal,
    AttachExcerpt,
    AttachPage,
    // Image attachments (`/image attach`, spec §9.10). Their own group: the
    // attachment budgets above are counted in estimated tokens, these in images,
    // megabytes and pixels — the same header over both would read as one scale.
    /// How many images one message may carry.
    ImageMaxCount,
    /// Per-file ceiling. Shown in **MB**, stored in bytes (`images.max_bytes`) —
    /// nobody types a byte count, and the provider limits are quoted in MB.
    ImageMaxBytes,
    /// Long-edge ceiling in pixels; `0` disables downscaling.
    ImageDownscale,
    /// Whether the chat's model names a pasted image (`images.name_pasted`, off).
    ImageNamePasted,
    // Self-model (narrative, prompt injection)
    SmMaxNarrative,
    SmNarrativeInPrompt,
    SmPromptCap,
    SmSummaryTarget,
    SmAutoReflect,
    SmAutoConsolidate,
    SmProtocol,
    NotesAutoConsolidate,
    NotesRecallIncludesSelf,
    // Interface
    /// The colour mode: the terminal's own background (system) or the theme's
    /// canvas (full). See spec §11.6, docs/history/theme-modes.md.
    IThemeMode,
    /// The **system** mode's theme — shown while that mode is the one in effect.
    ITheme,
    /// The **full** mode's theme — the row that takes `ITheme`'s place, under
    /// the same label, while the full mode is in effect. Two fields rather
    /// than one re-bound: each mode remembers its own choice.
    IFullTheme,
    /// Hand a copy to the terminal's clipboard too (OSC 52).
    IClipboardOsc52,
    /// Notifications (spec §11.12): the terminal escape, the bell, a ntfy topic,
    /// its token (a stored secret), whether the message's words go along.
    INotifyEscape,
    INotifyBell,
    INtfyUrl,
    INtfyToken,
    INotifyText,
    /// Automatic chat titling: after the user's message / after the reply / off.
    IAutoTitle,
    /// The interface language (axis B, docs/i18n-ui.md) — independent of the agent language.
    ILanguage,
    /// Compatibility mode for old terminals (emoji → safe glyphs).
    ICompat,
    /// Horizontal separators between rows of feed Markdown tables.
    ITableSeparators,
    /// Render ```mermaid blocks in the feed as a diagram (fallback — the source).
    IMermaid,
    /// The background of an unhighlighted code block in the feed: inverted / normal.
    ICodeBackground,
    /// Show the model's name next to the assistant's header in the feed.
    IModelName,
    /// Note the reply's reasoning tokens on the token counter (spec §11.3).
    ICounterReasoning,
    /// Note the conversation's cached share on the token counter (spec §11.3).
    ICounterCache,
    /// How many text rows the chat's input box grows to before it scrolls.
    IInputRows,
    /// Which end of the narrative the self-model screen (`F3`) lists observations from.
    ISmNoteOrder,
    ISpell,
    IDicts,
    /// Who answers the mouse inside the window: the app / the terminal
    /// (`interface.mouse`, spec §11.3).
    IMouse,
    /// The key that breaks the line in a multi-line field, and that the footers
    /// name: auto (the terminal's) / Shift+Enter / Alt+Enter / Ctrl+Enter / Ctrl+J.
    INewlineKey,
    /// Confirmation before `Ctrl+R`/`Ctrl+E` (irreversible operations).
    IConfirmKeys,
    /// Whether the search by content also finds messages of parked branches
    /// (`interface.search_parked_branches`, spec §11.2.1).
    ISearchBranches,
    /// Whether the search by content also finds what the assistant's tools
    /// returned (`interface.search_tool_results`, spec §11.2.1).
    ISearchToolResults,
    /// Copy "thoughts" (CoT) when copying the conversation (`F5`).
    ICopyThoughts,
    /// Copy tool-call parameters when copying the conversation.
    ICopyToolCalls,
    /// Copy tool-call results when copying the conversation.
    ICopyToolResults,
    // Profiles (dynamic)
    PSelect,
    PName,
    /// The profile's scaffold language (axis A, docs/history/i18n.md). Choice ru/en;
    /// locked once the profile has data.
    PLanguage,
    PSystem,
    PGreeting,
    /// What the feed and the `F5` export call the user in this profile's chats
    /// (`character_names.user`). Empty — the localized default (`YOU`). See spec §5.1.
    PUserName,
    /// The same for the assistant (`character_names.assistant`).
    PAssistantName,
    /// The profile's own voice under the active speech mode
    /// (`Profile::voices`, spec §11.9). Empty — the speech settings' voice.
    PVoice,
    /// The impersonation profile the assistant profile's chats use (a reference by
    /// id; the first option — "no reference", the shared default text). See spec §11.8.
    PImpProfile,
    /// The profile's time rows (`companion.time_rows`, spec §6.2): a companion
    /// feature, off by default.
    PTimeRows,
    /// The profile's notes in the prompt (`companion.notes_in_prompt`, spec §6.6).
    PNotesInPrompt,
    /// The profile's earlier conversations in the prompt
    /// (`companion.earlier_chats`, spec §6.6).
    PEarlierChats,
    /// The companion's follow-ups (spec §9.3.6) — a switch, then its quiet
    /// hours and the day's cap.
    PFollowups,
    PQuietFrom,
    PQuietUntil,
    PFollowupsPerDay,
    /// A notification when the companion writes unasked (spec §11.12).
    PNotify,
    /// Each reply spoken as it lands (`companion.speak_replies`, spec §11.9).
    PSpeakReplies,
    /// The profile's messenger bridge (ADR 0013, spec §11.13): the switch, and
    /// its bot's token — a secret kept under the profile.
    PBridge,
    PBridgeToken,
    /// A profile tool toggle by index in the catalog.
    PTool(usize),
    // Impersonation profiles (the "Impersonation" subsection of "Profiles"; the list
    // lives in `AppConfig.impersonation_profiles`).
    /// The impersonation profile selector.
    IpSelect,
    IpName,
    IpSystem,
}

/// How a field is edited (for rendering and key handling).
enum FieldKind {
    /// A boolean toggle (Space flips it).
    Toggle(bool),
    /// A cyclic choice among options (←/→ cycle it).
    Choice(String),
    /// Text/number (Enter opens the editor).
    Text(String),
}

/// A field row: identifier, label, the current value representation, and the
/// semantic group (for the group header and toggle counter; `""` — outside a
/// group, no header). Values are aligned on a single column across the whole
/// section ([`helpers::section_label_col`]); the group doesn't affect the column.
struct FieldRow {
    id: FieldId,
    label: String,
    kind: FieldKind,
    group: &'static str,
    /// A short inline hint right of the value (a tool's description). `None` — none.
    hint: Option<&'static str>,
    /// A human-readable field description (the settings bottom panel + the search
    /// trap). Lives next to the label — set when building the row via [`FieldRow::describe`]
    /// (previously — a separate `field_description(id)` match). `None` — no description.
    /// `String` (not `&'static`): MCP-tool descriptions are dynamic
    /// server text (full display is an antidote to tool-poisoning, spec §9.6).
    description: Option<String>,
    /// Draw the value and hint in warning color — this row needs attention. It
    /// is raised for several unrelated reasons: a tool enabled in the profile but
    /// disabled by a global gate, an MCP server whose catalog changed, an
    /// environment variable whose source is missing.
    warn: bool,
    /// An expanded explanation printed under the description when there is one to
    /// give (today: the global gate). Kept apart from [`Self::warn`] — tying one
    /// fixed sentence to that flag printed the gate explanation on rows that had
    /// nothing to do with a gate.
    warn_note: Option<String>,
}

impl FieldRow {
    /// Attaches a field's description (builder-style: `row(...).describe("…")`).
    fn describe(mut self, d: impl Into<String>) -> Self {
        self.description = Some(d.into());
        self
    }
}

/// The active text-field editor (a popup).
struct Editor {
    field: FieldId,
    input: InputBox,
    /// A multiline editor (system message and greeting): wraps long
    /// lines, `Shift+Enter` inserts a line break, a large popup. Other fields —
    /// single-line.
    multiline: bool,
    /// A validation error (e.g. "need a number"), already in the interface
    /// language: the editor doesn't close on `Enter`, the label turns red.
    /// `None` — the input is valid.
    error: Option<String>,
    /// The list of names under the strip, for a field that holds a path
    /// (docs/research/settings-path-completion.md); `None` — another field.
    paths: Option<paths::PathList>,
}

/// Focus: the left section menu or the field list on the right.
#[derive(PartialEq)]
enum Focus {
    Menu,
    Fields,
}

/// The value of one store as it was **before** a single edit — the mirror of the
/// intent that edit produced. Each edit touches exactly one store (`save_config()`
/// **or** `save_profile()`, never both), so a step restores exactly what changed.
enum EditValue {
    Config(Box<AppConfig>),
    Profile(Box<Profile>),
}

/// One undoable edit. See docs/history/settings-undo.md.
struct EditStep {
    before: EditValue,
    /// The field the edit acted on — the coalescing key (U2): a run of edits to the
    /// same field collapses into one step. `None` for edits with no focused field
    /// (persona `Ctrl+N`/`Ctrl+D`), which therefore never coalesce — otherwise
    /// creating two personas would be undone by a single press.
    field: Option<FieldId>,
}

/// A snapshot taken **before** dispatching a key that could commit an edit. Holds
/// both stores because the kind of edit is only known from the intent afterwards;
/// [`SettingsScreen::record_edit`] keeps the relevant half and drops the rest, so a
/// *stored* [`EditStep`] stays small.
struct PendingEdit {
    config: AppConfig,
    profiles: Vec<Profile>,
    field: Option<FieldId>,
}

/// How many edits back `Ctrl+Z` can reach within one visit to the screen.
const UNDO_CAP: usize = 50;

/// One field-search target: jump coordinates + text for display/matching.
struct SearchHit {
    /// The field itself. Used to match a field **across** two index builds: a mode
    /// change alters which fields are visible, so comparing by position would be
    /// wrong exactly where it matters (see `jump_to_changed`).
    id: FieldId,
    section_idx: usize,
    /// The subsection to jump to (a discriminant; `None` — a section with no subsections).
    subsection: Option<usize>,
    /// The field's index in the matching subsection's `*_fields()`.
    field_idx: usize,
    /// "Section › Group › Label" for display.
    crumb: String,
    /// The field's current value (truncated for display).
    value: String,
    /// The match trap (lowercase): section + group + label + description + hint.
    haystack: String,
}

/// The field-search overlay (`/`): a query line + a flat filtered result set.
struct SearchState {
    input: InputBox,
    /// The results list's scroll position (see [`ListScroll`]).
    scroll: ListScroll,
    /// The full index of fields across all sections/subsections (built on open).
    all: Vec<SearchHit>,
    /// Indices into `all` that passed the query filter.
    results: Vec<usize>,
    selected: usize,
}

/// The Choice-field value picker popup (Enter): the option list with the current one marked.
struct ChoiceState {
    field: FieldId,
    options: Vec<String>,
    selected: usize,
    /// The option list's scroll position — the popup is capped at the screen's
    /// height, so a long option set does scroll (see [`ListScroll`]).
    scroll: ListScroll,
}

/// The settings screen: a working copy of the configuration and profiles + navigation state.
pub struct SettingsScreen {
    config: AppConfig,
    profiles: Vec<Profile>,
    section_idx: usize,
    field_idx: usize,
    focus: Focus,
    /// The selected profile in the "Profiles" section.
    profile_idx: usize,
    /// The selected impersonation profile in the "Impersonation" subsection of
    /// "Profiles" (an index into `config.impersonation_profiles`).
    imp_profile_idx: usize,
    /// The selected MCP server in the "Plugins" section (an index into
    /// `config.mcp.servers`). Clamped by `refresh` — the list can shrink under
    /// an undo. See spec §9.6.
    mcp_server_idx: usize,
    /// A profile creation (`Ctrl+N`) is in flight: the orchestrator owns the profile
    /// list, so the new profile only arrives with the next `Settings` snapshot —
    /// [`SettingsScreen::refresh`] then selects whichever profile is new. One-shot.
    pending_profile_select: bool,
    /// The active subsections. Model — three tabs (Assistant/Impersonation/Embeddings);
    /// Sampling/Profiles — two (Assistant/Impersonation).
    model_sub: ModelTab,
    sampling_sub: Subsection,
    profile_sub: Subsection,
    editor: Option<Editor>,
    /// The field-search overlay (`/`); `None` — closed.
    search: Option<SearchState>,
    /// The Choice-field value picker popup (Enter); `None` — closed.
    choice: Option<ChoiceState>,
    /// The model picker (Enter on a model row); `None` — closed. See
    /// [`picker`] and docs/research/model-picker.md.
    picker: Option<picker::PickerState>,
    /// The review of an MCP server's held tools (Enter on its row); `None` —
    /// closed. See [`review`] and docs/research/mcp-2026.md §9 (S3b).
    review: Option<review::ReviewState>,
    /// What each slot's catalogue last answered, kept for this visit to the
    /// screen (N6): re-opening the picker asks nothing, `Ctrl+R` inside it does.
    ///
    /// Keyed by the slot **and** what it pointed at
    /// ([`SettingsScreen::slot_source`]) — a slot's provider changes while the
    /// screen is open, and one list must never be shown under another provider.
    catalogues: Vec<(
        crate::shared::api::catalogue::ModelSlot,
        String,
        crate::shared::api::catalogue::CatalogueAnswer,
    )>,
    /// What each slot's in-flight question was asked for, so a late answer is
    /// filed under the provider it was about rather than the one now selected.
    asked: Vec<(crate::shared::api::catalogue::ModelSlot, String)>,
    /// A snapshot of server statuses (chat/embeddings/impersonation) — chips in the
    /// "Model/server" section. Updated by `app` from the `ServerStatus` event. See spec §11.6.
    statuses: ServerStatuses,
    /// What the engine said about how many requests it serves at once
    /// (`AppEvent::EngineSlots`, a `llama-server`'s `total_slots`): the hint
    /// next to the `sessions` field of the "Model/server" section, never its
    /// value (spec §11.6). `None` — the engine cannot say.
    engine_slots: Option<u32>,
    /// The sampling fields the endpoint's catalogue published for the configured
    /// model (`AppEvent::EngineSamplingFields`): what the sampling group offers is
    /// narrowed to it, so a gateway stops showing knobs it drops on the way
    /// (spec §8, docs/history/gateway-capabilities.md). `None` — the endpoint said
    /// nothing, and nothing narrows.
    engine_sampling_fields: Option<std::sync::Arc<[String]>>,
    /// Ids of profiles with a locked scaffold language (the profile has data —
    /// the "Language" field is drawn locked, edits are gated). From the `Settings`
    /// snapshot (computed by the orchestrator). See docs/history/i18n.md.
    language_locked: Vec<uuid::Uuid>,
    /// The MCP-host snapshot (from the `Settings` event): the dynamic tool catalog
    /// (appended to the static `tool_catalog()` for profile toggles) +
    /// server statuses (rows in the "Plugins" section, TOFU confirmation).
    /// Empty until servers come up/while MCP is off. See spec §9.6.
    mcp: crate::features::tools::mcp::McpSnapshot,
    /// Which secrets are stored on **this** machine (from the `Settings`
    /// snapshot): provider keys, the backup password, MCP environment values.
    /// Every secret field shows its status from this list; the screen never holds
    /// the secrets themselves. See `shared::secrets`, docs/research/api-key-storage.md.
    secrets_present: Vec<crate::shared::secrets::SecretKey>,
    /// The last MCP import's outcome (`AppEvent::McpImportResult`) — shown as the
    /// import row's value, where the user is standing. See §9 of
    /// docs/history/mcp-server-editor.md.
    mcp_import_result: Option<String>,
    /// Edits made during **this visit**, newest last (`Ctrl+Z`). The screen is built
    /// fresh on every `Ctrl+P`, so the stack scopes to one sitting — which is the
    /// span the "I just changed something by accident" question covers. See
    /// docs/history/settings-undo.md.
    undo: Vec<EditStep>,
    /// Undone edits available for `Ctrl+Y`; cleared by any fresh edit.
    redo: Vec<EditStep>,
    /// Scroll positions of the two panes' lists. Kept between frames — that is
    /// what makes `↑` walk the selection to the top row before the pane starts
    /// scrolling, symmetrically with `↓` (see [`ListScroll`]).
    menu_scroll: ListScroll,
    fields_scroll: ListScroll,
    /// The field pane's rows as last drawn: the field each list row shows,
    /// `None` for a group header — what a click and the wheel select by
    /// (docs/research/mouse-always-captured.md F11, F12).
    fields_rows: Vec<Option<usize>>,
    /// The open editor's, filter's or search line's mouse gesture.
    field_gesture: crate::widgets::input_box::FieldGesture,
    /// The subsection tabs as last drawn, for a click on one.
    sub_tabs: crate::shared::ui::TabHits,
}

// ---------- submodules (a breakup of a god object: docs/history/refactoring-god-objects.md) ----------

mod apply;
mod catalog;
mod choice;
mod helpers;
mod mouse;
mod paths;
mod picker;
mod render;
mod review;
mod search;
mod spec;

#[cfg(test)]
mod paths_tests;
#[cfg(test)]
mod tests;
