# Comet

Fast, lightweight launcher for Linux desktops. Tauri v2, React, TypeScript, Tailwind, shadcn/ui.

## Run on Linux

Install Bun and the normal Tauri Linux prerequisites for your distro, then run:

```sh
bun install
bun tauri dev
```

Comet starts hidden. Press `Ctrl+Space` to show the launcher, type to filter installed `.desktop` apps, press `Enter` to launch, or `Esc` to hide.

App discovery scans:

- `/usr/share/applications`
- `~/.local/share/applications`
- `/var/lib/flatpak/exports/share/applications`
- `~/.local/share/flatpak/exports/share/applications`

Wayland caveat: global shortcuts depend on compositor/portal support. If `Ctrl+Space` cannot be registered, Comet logs the failure and keeps running; launch the window through app focus or future settings once shortcut configuration exists.

Styling baseline:

- Tailwind CSS v4 runs through `@tailwindcss/vite`.
- shadcn/ui config lives in `components.json`.
- `@/components`, `@/lib`, and `@/lib/utils` resolve through Vite and TypeScript aliases.

## Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
