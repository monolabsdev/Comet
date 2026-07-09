mod commands;
mod core;
mod linux;
mod store;

use commands::CommandRegistry;
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(CommandRegistry::new())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            let _ = commands::show_window(app);
        }))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_commands,
            commands::search_commands,
            commands::run_command,
            commands::reload_index,
            commands::hide_launcher,
            commands::show_launcher
        ])
        .setup(|app| {
            #[cfg(desktop)]
            {
                use tauri_plugin_global_shortcut::{Code, Modifiers, ShortcutState};

                let plugin = tauri_plugin_global_shortcut::Builder::new()
                    .with_shortcuts(["ctrl+space", "alt+space"])
                    .map_err(|err| {
                        eprintln!("global shortcut unavailable: {err}");
                        err
                    })?
                    .with_handler(|app, shortcut, event| {
                        if event.state == ShortcutState::Pressed
                            && (shortcut.matches(Modifiers::CONTROL, Code::Space)
                                || shortcut.matches(Modifiers::ALT, Code::Space))
                        {
                            let _ = commands::show_window(app);
                        }
                    })
                    .build();

                if let Err(err) = app.handle().plugin(plugin) {
                    eprintln!("global shortcut registration failed: {err}");
                } else {
                    eprintln!("global shortcuts registered: Ctrl+Space, Alt+Space");
                }
            }

            if std::env::var("COMET_SHOW_ON_START").as_deref() == Ok("1") {
                let _ = commands::show_window(app.handle());
            }

            let _ = store::Settings::load();
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
