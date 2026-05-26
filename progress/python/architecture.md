# Architecture

Universal Hypr Shell is built as a Python-based CLI application that manages configuration manifests and generates runtime artifacts.

## Technology Stack
- **Language:** Python 3 (developed with Python 3.14).
- **Shell:** Utilizes Zsh for executing backend commands.
- **Data Format:** JSON for manifests and state.

## Components

### 1. Configuration Manifests
- **Backends (`config/backends/`):** JSON files defining how to detect, start, stop, and reload specific shell stacks.
- **Themes (`themes/`):** JSON files defining wallpaper, fonts, icons, cursors, and a color palette.
- **Detection Logic:** Supports both simple process name detection and advanced `detect_regex` to distinguish between similar frameworks (e.g., matching the full command line for multiple Quickshell instances).

### 2. Runtime Management
- **State (`runtime/state.json`):** Persists the currently active backend and theme.
- **Generated Artifacts (`runtime/generated/`):** Exported theme values in various formats for backend consumption:
    - `current-theme.json`
    - `current-theme.css`
    - `current-theme.scss`
    - `current-theme.qml`
    - `current-theme.env`
    - `~/.cache/ambxst/colors.json` (Material 3 compatible export for Ambxst)

### 3. Hyprland Integration (`~/.config/hypr/generated/`)
The CLI generates several `.conf` files that should be sourced in the main Hyprland configuration.
- `uhs-core.conf`: Environment variables and core sources.
- `uhs-startup.conf`: Backend-specific execution commands. Now includes an automated cleanup block to disable the HyDE stack (Waybar, Eww, Rofi, etc.) when non-HyDE backends are active.
- `uhs-keybindings.conf`: Keybinding sources for the active backend. Skips `source` line if no path is provided in the manifest.
- `uhs-windowrules.conf`: Window rule sources for the active backend. Skips `source` line if no path is provided in the manifest.

### 4. Backend Script Patching
To ensure a seamless experience when using non-HyDE backends, key HyDE utility scripts (`volumecontrol.sh`, `brightnesscontrol.sh`) have been patched. These patches detect the UHS active backend and suppress native HyDE notifications if a different stack (like Noctalia or Ambxst) is active.

### 5. CLI Core (`uhs/app.py`)
- **Backend Class:** Handles command rendering and process detection. Supports backgrounding commands (e.g., `&`) and regex-based PID identification via `pgrep -f`.
- **Theme Engine:** Manages the transformation of theme manifests into runtime artifacts.
- **Switching Logic:** Orchestrates the teardown of old stacks and the setup of new ones. `stop_other_stacks` is enabled by default to ensure clean transitions.
