use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CommandKind {
    App,
    Internal,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CometCommand {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub icon: Option<String>,
    pub kind: CommandKind,
    pub categories: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct LaunchSpec {
    pub program: String,
    pub args: Vec<String>,
    pub terminal: bool,
}

#[derive(Clone, Debug)]
pub enum CommandAction {
    Launch(LaunchSpec),
    Internal(InternalCommand),
}

#[derive(Clone, Debug)]
pub enum InternalCommand {
    ReloadIndex,
    Settings,
    Quit,
    OpenConfigFolder,
}

#[derive(Clone, Debug)]
pub struct RegistryEntry {
    pub command: CometCommand,
    pub action: CommandAction,
}
