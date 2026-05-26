# Current State

The project is currently in a functional prototype stage with a robust core for orchestration, theme generation, and a modern GUI.

## Implemented Functionality
- **CLI Commands:**
    - `doctor`: Validates environment and backend requirements.
    - `status`: Shows current active state and running processes with regex-based disambiguation.
    - `switch`: Performs a full transition between themes/backends.
- **GTK GUI (`uhs-gui`):**
    - A modern **GTK4 + libadwaita** standalone window.
    - Displays current active backend and theme.
    - Allows visual selection of themes with an "Apply" button.
- **Theme Generation:** Exports theme palettes to CSS, SCSS, QML, ENV, and Material 3 JSON.
- **Backend Support:** Full integration for HyDE, Whisker, Noctalia, and Ambxst.
- **Conflict Management:** Automated HyDE stack suppression on startup for non-HyDE backends.

## Recent Fixes & Enhancements
- **Hyprland v0.55.2 Compatibility:** Implemented a `Sanitizer` class in `app.py` to automatically modernize legacy Hyprland syntax (e.g., `pseudotile`, `togglesplit`, `idle_inhibit`).
- **Automated Config Patching:** Added `fix-configs` command and integrated sanitization into the `switch` workflow to prevent "red bar" errors after Hyprland updates.
- **GTK UI:** Implemented a new visual front-end using GTK4 and libadwaita.
- **Ambxst Full Operation:** Resolved "incomplete" state by installing `axctl`, fonts, and utilities.

## Known Limitations
- **Hyprland Assumption:** Assumes Hyprland is already running and `hyprctl` is available.
