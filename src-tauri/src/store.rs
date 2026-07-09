#[allow(dead_code)]
#[derive(Default)]
pub struct UsageHistory;

#[allow(dead_code)]
#[derive(Default)]
pub struct Settings {
    pub shortcut: String,
    pub theme: String,
}

impl Settings {
    pub fn load() -> Self {
        Self {
            shortcut: "Ctrl+Space".into(),
            theme: "system".into(),
        }
    }
}
