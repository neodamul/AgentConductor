//! Startup requests accepted from the native page.
use super::*;

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Request {
    WorkspaceBriefing {},
    GoalResult {
        slug: String,
    },
    GoalUsage {
        slug: String,
    },
    GoalFolder {
        slug: String,
        #[serde(default)]
        open: bool,
    },
    DeleteGoal {
        revision: String,
        slug: String,
        goal: String,
        root: PathBuf,
    },
    StopPlanning {},
    CachePreview {},
    AgentSessions {},
    StopSession {
        run: String,
    },
    CleanSessions {
        sessions: Vec<(String, String)>,
    },
    CacheClear {
        digest: String,
    },
    McpSave {
        revision: String,
        settings: String,
    },
    McpDiscover {
        revision: String,
        server: String,
    },
    /// GitHub #1316: the applied Jira/Confluence evidence, read-only (also on a completed Goal).
    McpApplied {},
    McpPreview {
        revision: String,
        /// GitHub #903: fetch only the documents the last preview failed to read.
        #[serde(default)]
        retry: bool,
    },
    Chat {
        revision: String,
        text: String,
    },
    ChatHistory {},
    OpenChatLink {
        url: String,
    },
    ChatReset {},
    OptimizeGoal {
        revision: String,
        goal: String,
        #[serde(default)]
        answers: String,
    },
    McpApply {
        revision: String,
        preview_id: String,
        selected: Vec<String>,
    },
    Snapshot {
        #[serde(default)]
        quota_refresh_last: std::collections::BTreeMap<String, u64>,
        #[serde(default)]
        mcp_result: bool,
        /// DD-71: icon data URLs only when the page asks for them.
        #[serde(default)]
        icons: bool,
    },
    Save {
        revision: String,
        /// Boxed: the workspace configuration dwarfs every other request.
        config: Box<Config>,
    },
    SaveAutoMerge {
        revision: String,
        enabled: bool,
    },
    Quota {
        revision: String,
        agent: String,
    },
    Discover {
        revision: String,
        agent: String,
        #[serde(default)]
        recheck: bool,
    },
    Catalog {
        revision: String,
        agent: String,
        catalog: ModelCatalog,
        #[serde(default)]
        probe_timeout_seconds: Option<u16>,
    },
    Prepare {
        revision: String,
        /// DD-61: slug for a new goal; suggested from the goal when absent.
        #[serde(default)]
        slug: Option<String>,
    },
    NextPhase {
        revision: String,
    },
    SavePlanRules {
        revision: String,
        scope: String,
        #[serde(default)]
        text: Option<String>,
    },
    Draft {
        revision: String,
    },
    ReadPlan {
        revision: String,
        path: PathBuf,
        #[serde(default)]
        slug: Option<String>,
    },
    BaselineStatus {},
    CommitBaseline {
        revision: String,
    },
    IgnoreOsFiles {
        revision: String,
    },
    NewGoal {
        revision: String,
    },
    SelectGoal {
        revision: String,
        slug: String,
    },
    CreateSlug {
        revision: String,
        #[serde(default)]
        slug: Option<String>,
    },
    SaveProfiles {
        revision: String,
        profiles: Vec<AgentProfile>,
        /// DD-74: old ID → new ID for agents renamed in this save.
        #[serde(default)]
        renames: std::collections::BTreeMap<String, String>,
    },
    ExportSettings {
        revision: String,
        folder: PathBuf,
    },
    PreviewSettings {
        folder: PathBuf,
    },
    ImportSettings {
        revision: String,
        folder: PathBuf,
        keep_verified: bool,
    },
    Edit {
        revision: String,
        #[serde(default)]
        digest: Option<String>,
        tasks: Vec<Task>,
        workspace_mode: WorkspaceMode,
    },
    Start {
        revision: String,
        digest: String,
    },
    /// DD-79: messenger settings and whether a URL is saved (the URL is never returned).
    Messenger {},
    TestMessenger {
        settings: crate::messenger::Settings,
        #[serde(default)]
        url: Option<String>,
    },
    SaveMessenger {
        revision: String,
        settings: crate::messenger::Settings,
        /// `None` keeps the saved URL; `Some("")` removes it.
        #[serde(default)]
        url: Option<String>,
        /// DD-81 secrets, same convention: Slack bot token, relay URL and relay secret.
        #[serde(default)]
        token: Option<String>,
        #[serde(default)]
        relay_url: Option<String>,
        #[serde(default)]
        relay_secret: Option<String>,
    },
}
