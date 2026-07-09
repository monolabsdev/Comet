use crate::{
    core::{CometCommand, CommandAction, CommandKind, InternalCommand, RegistryEntry},
    linux,
};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

pub struct CommandRegistry {
    entries: Mutex<Vec<RegistryEntry>>,
}

impl CommandRegistry {
    pub fn new() -> Self {
        Self {
            entries: Mutex::new(build_entries()),
        }
    }

    pub fn all(&self) -> Vec<CometCommand> {
        self.entries
            .lock()
            .expect("registry poisoned")
            .iter()
            .map(|entry| entry.command.clone())
            .collect()
    }

    pub fn search(&self, query: &str) -> Vec<CometCommand> {
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return self.all();
        }

        let mut ranked = self
            .entries
            .lock()
            .expect("registry poisoned")
            .iter()
            .filter_map(|entry| score(&entry.command, &needle).map(|score| (score, entry.command.clone())))
            .collect::<Vec<_>>();

        ranked.sort_by_key(|(score, command)| (*score, command.title.to_lowercase()));
        ranked.into_iter().map(|(_, command)| command).collect()
    }

    pub fn reload(&self) {
        *self.entries.lock().expect("registry poisoned") = build_entries();
    }

    pub fn run(&self, app: &AppHandle, command_id: &str) -> Result<(), String> {
        let action = self
            .entries
            .lock()
            .expect("registry poisoned")
            .iter()
            .find(|entry| entry.command.id == command_id)
            .map(|entry| entry.action.clone())
            .ok_or_else(|| format!("unknown command: {command_id}"))?;

        match action {
            CommandAction::Launch(spec) => linux::launch(&spec),
            CommandAction::Internal(InternalCommand::ReloadIndex) => {
                self.reload();
                Ok(())
            }
            CommandAction::Internal(InternalCommand::Settings) => Ok(()),
            CommandAction::Internal(InternalCommand::Quit) => {
                app.exit(0);
                Ok(())
            }
            CommandAction::Internal(InternalCommand::OpenConfigFolder) => {
                std::fs::create_dir_all(linux::config_dir()).map_err(|err| err.to_string())?;
                open_path(linux::config_dir())
            }
        }
    }
}

#[tauri::command]
pub fn get_commands(registry: tauri::State<CommandRegistry>) -> Vec<CometCommand> {
    registry.all()
}

#[tauri::command]
pub fn search_commands(
    registry: tauri::State<CommandRegistry>,
    query: String,
) -> Vec<CometCommand> {
    registry.search(&query)
}

#[tauri::command]
pub fn run_command(
    app: AppHandle,
    registry: tauri::State<CommandRegistry>,
    command_id: String,
) -> Result<(), String> {
    registry.run(&app, &command_id)
}

#[tauri::command]
pub fn reload_index(registry: tauri::State<CommandRegistry>) {
    registry.reload();
}

#[tauri::command]
pub fn show_launcher(app: AppHandle) -> Result<(), String> {
    show_window(&app)
}

#[tauri::command]
pub fn hide_launcher(app: AppHandle) -> Result<(), String> {
    app.get_webview_window("main")
        .ok_or_else(|| "main window missing".to_string())?
        .hide()
        .map_err(|err| err.to_string())
}

pub fn show_window(app: &AppHandle) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "main window missing".to_string())?;
    window.center().map_err(|err| err.to_string())?;
    window.show().map_err(|err| err.to_string())?;
    window.set_focus().map_err(|err| err.to_string())
}

fn build_entries() -> Vec<RegistryEntry> {
    let mut entries = internal_entries();

    entries.extend(linux::scan_desktop_apps().into_iter().filter_map(|app| {
        let spec = linux::launch_spec(&app.exec, app.terminal)?;
        let id = format!("app:{}", app.exec);
        let subtitle = app
            .generic_name
            .clone()
            .or(app.comment.clone())
            .or_else(|| Some(app.exec.clone()));

        Some(RegistryEntry {
            command: CometCommand {
                id,
                title: app.name,
                subtitle,
                icon: app.icon,
                kind: CommandKind::App,
                categories: app.categories,
            },
            action: CommandAction::Launch(spec),
        })
    }));

    entries
}

fn internal_entries() -> Vec<RegistryEntry> {
    [
        (
            "internal:reload",
            "Reload App Index",
            "Rescan installed Linux desktop apps",
            InternalCommand::ReloadIndex,
        ),
        (
            "internal:settings",
            "Open Comet Settings",
            "Settings placeholder",
            InternalCommand::Settings,
        ),
        (
            "internal:quit",
            "Quit Comet",
            "Close Comet",
            InternalCommand::Quit,
        ),
        (
            "internal:config",
            "Open Config Folder",
            "~/.config/comet",
            InternalCommand::OpenConfigFolder,
        ),
    ]
    .into_iter()
    .map(|(id, title, subtitle, command)| RegistryEntry {
        command: CometCommand {
            id: id.into(),
            title: title.into(),
            subtitle: Some(subtitle.into()),
            icon: None,
            kind: CommandKind::Internal,
            categories: Vec::new(),
        },
        action: CommandAction::Internal(command),
    })
    .collect()
}

fn score(command: &CometCommand, needle: &str) -> Option<u16> {
    let title = command.title.to_lowercase();
    let subtitle = command.subtitle.clone().unwrap_or_default().to_lowercase();
    let haystack = format!("{title} {subtitle} {}", command.categories.join(" ").to_lowercase());

    if title == needle {
        Some(0)
    } else if title.starts_with(needle) {
        Some(10)
    } else if title.contains(needle) {
        Some(30)
    } else if fuzzy_match(&haystack, needle) {
        Some(60)
    } else {
        None
    }
}

fn fuzzy_match(haystack: &str, needle: &str) -> bool {
    let mut chars = needle.chars();
    let mut current = chars.next();

    for ch in haystack.chars() {
        if Some(ch) == current {
            current = chars.next();
            if current.is_none() {
                return true;
            }
        }
    }

    needle.is_empty()
}

fn open_path(path: std::path::PathBuf) -> Result<(), String> {
    std::process::Command::new("xdg-open")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|err| format!("failed to open config folder: {err}"))
}
