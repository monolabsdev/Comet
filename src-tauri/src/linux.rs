use crate::core::LaunchSpec;
use std::{
    collections::HashMap,
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Debug)]
pub struct DesktopEntry {
    pub name: String,
    pub generic_name: Option<String>,
    pub comment: Option<String>,
    pub exec: String,
    pub icon: Option<String>,
    pub categories: Vec<String>,
    pub terminal: bool,
}

pub fn scan_desktop_apps() -> Vec<DesktopEntry> {
    desktop_dirs()
        .into_iter()
        .filter_map(|dir| fs::read_dir(dir).ok())
        .flat_map(|items| items.filter_map(Result::ok))
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "desktop"))
        .filter_map(|path| parse_desktop_file(&path).ok().flatten())
        .collect()
}

pub fn launch(spec: &LaunchSpec) -> Result<(), String> {
    let mut command = if spec.terminal {
        let mut terminal = Command::new("x-terminal-emulator");
        terminal.arg("-e").arg(&spec.program).args(&spec.args);
        terminal
    } else {
        let mut direct = Command::new(&spec.program);
        direct.args(&spec.args);
        direct
    };

    command
        .spawn()
        .map(|_| ())
        .map_err(|err| format!("failed to launch {}: {err}", spec.program))
}

pub fn launch_spec(exec: &str, terminal: bool) -> Option<LaunchSpec> {
    let cleaned = strip_placeholders(exec);
    let mut parts = split_exec(&cleaned);
    if parts.is_empty() {
        return None;
    }

    Some(LaunchSpec {
        program: parts.remove(0),
        args: parts,
        terminal,
    })
}

pub fn config_dir() -> PathBuf {
    home_dir()
        .map(|home| home.join(".config").join("comet"))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn desktop_dirs() -> Vec<PathBuf> {
    vec![
        PathBuf::from("/usr/share/applications"),
        expand_home("~/.local/share/applications"),
        PathBuf::from("/var/lib/flatpak/exports/share/applications"),
        expand_home("~/.local/share/flatpak/exports/share/applications"),
    ]
}

fn parse_desktop_file(path: &Path) -> io::Result<Option<DesktopEntry>> {
    let text = fs::read_to_string(path)?;
    let fields = parse_desktop_fields(&text);

    if is_true(fields.get("NoDisplay")) || is_true(fields.get("Hidden")) {
        return Ok(None);
    }

    let Some(name) = fields.get("Name").filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let Some(exec) = fields.get("Exec").filter(|value| !value.is_empty()) else {
        return Ok(None);
    };

    Ok(Some(DesktopEntry {
        name: name.to_string(),
        generic_name: fields.get("GenericName").cloned(),
        comment: fields.get("Comment").cloned(),
        exec: exec.to_string(),
        icon: fields.get("Icon").cloned(),
        categories: fields
            .get("Categories")
            .map(|value| {
                value
                    .split(';')
                    .filter(|part| !part.is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
        terminal: is_true(fields.get("Terminal")),
    }))
}

fn parse_desktop_fields(text: &str) -> HashMap<String, String> {
    let mut in_desktop_entry = false;
    let mut fields = HashMap::new();

    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_desktop_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_desktop_entry {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            let base_key = key.split_once('[').map_or(key, |(base, _)| base);
            fields.entry(base_key.to_string()).or_insert(value.to_string());
        }
    }

    fields
}

fn strip_placeholders(exec: &str) -> String {
    let mut out = String::with_capacity(exec.len());
    let mut chars = exec.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '%' {
            match chars.peek().copied() {
                Some('%') => {
                    out.push('%');
                    chars.next();
                }
                Some('f' | 'F' | 'u' | 'U' | 'i' | 'c' | 'k') => {
                    chars.next();
                }
                _ => out.push(ch),
            }
        } else {
            out.push(ch);
        }
    }

    out
}

fn split_exec(exec: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut quote = None;
    let mut escaped = false;

    for ch in exec.chars() {
        if escaped {
            current.push(ch);
            escaped = false;
            continue;
        }
        match ch {
            '\\' => escaped = true,
            '"' | '\'' if quote == Some(ch) => quote = None,
            '"' | '\'' if quote.is_none() => quote = Some(ch),
            ch if ch.is_whitespace() && quote.is_none() => {
                if !current.is_empty() {
                    args.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(ch),
        }
    }
    if !current.is_empty() {
        args.push(current);
    }

    args
}

fn is_true(value: Option<&String>) -> bool {
    value.is_some_and(|value| value.eq_ignore_ascii_case("true"))
}

fn expand_home(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/") {
        if let Some(home) = home_dir() {
            return home.join(rest);
        }
    }
    PathBuf::from(path)
}

fn home_dir() -> Option<PathBuf> {
    env::var_os("HOME").map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_desktop_placeholders_and_splits_quotes() {
        let spec = launch_spec(r#"my-app --name "hello world" %U %i %% "#, false).unwrap();
        assert_eq!(spec.program, "my-app");
        assert_eq!(spec.args, ["--name", "hello world", "%"]);
    }
}
