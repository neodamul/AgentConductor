use super::*;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub kind: Kind,
    #[serde(default = "all_events")]
    pub events: Vec<String>,
    /// Company webhook body; `None` means `{"text":"{{text}}"}`.
    #[serde(default)]
    pub template: Option<String>,
    /// The goal text is sent only when allowed (data minimization, NFR-17).
    #[serde(default)]
    pub include_goal: bool,
    /// DD-81: listed approvers may answer pending tool requests from the messenger.
    #[serde(default)]
    pub decisions: bool,
    /// DD-230: listed talkers may chat with the coordinator from the messenger.
    #[serde(default)]
    pub conversation: bool,
    /// Slack user IDs, or relay user names, allowed to chat (separate from `approvers`).
    #[serde(default)]
    pub talkers: Vec<String>,
    /// Slack channel ID read for replies (`C0123…`).
    #[serde(default)]
    pub slack_channel: Option<String>,
    /// Slack user IDs, or relay user names, allowed to decide.
    #[serde(default)]
    pub approvers: Vec<String>,
}

impl Settings {
    pub(crate) fn clear_shared_authority(&mut self) {
        self.enabled = false;
        self.decisions = false;
        self.approvers.clear();
        // DD-229/230: one sanitizer for every identity field a file could use to redirect authority.
        self.conversation = false;
        self.talkers.clear();
        self.slack_channel = None;
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: false,
            kind: Kind::Slack,
            events: all_events(),
            template: None,
            include_goal: false,
            decisions: false,
            conversation: false,
            talkers: vec![],
            slack_channel: None,
            approvers: vec![],
        }
    }
}

fn all_events() -> Vec<String> {
    EVENTS.iter().map(|e| e.to_string()).collect()
}
