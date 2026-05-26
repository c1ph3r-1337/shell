use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use regex::Regex;
use walkdir::WalkDir;
use std::process::Command;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Backend {
    pub name: String,
    pub framework: String,
    pub backend_root: String,
    pub detect_processes: Vec<String>,
    pub required_commands: Vec<String>,
    pub integration_commands: Vec<String>,
    pub hypr_keybindings: String,
    pub hypr_windowrules: String,
    pub stop_commands: Vec<String>,
    pub start_commands: Vec<String>,
    pub reload_commands: Vec<String>,
    #[serde(default)]
    pub detect_regex: String,
    #[serde(default)]
    pub notes: String,
}

impl Backend {
    pub fn resolved_root(&self) -> PathBuf {
        PathBuf::from(shellexpand::tilde(&self.backend_root).into_owned())
    }

    pub fn resolved_hypr_keybindings(&self) -> PathBuf {
        PathBuf::from(shellexpand::tilde(&self.hypr_keybindings).into_owned())
    }

    pub fn resolved_hypr_windowrules(&self) -> PathBuf {
        PathBuf::from(shellexpand::tilde(&self.hypr_windowrules).into_owned())
    }

    pub fn is_running(&self, sys: &mut System) -> bool {
        sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::default()
                .with_user(UpdateKind::Always)
                .with_cmd(UpdateKind::Always),
        );

        if !self.detect_regex.is_empty() {
            if let Ok(re) = Regex::new(&self.detect_regex) {
                return sys.processes().values().any(|p| {
                    let cmd_str = p.cmd().iter().map(|s| s.to_string_lossy()).collect::<Vec<_>>().join(" ");
                    re.is_match(&cmd_str)
                });
            }
        }

        sys.processes().values().any(|p| {
            let name = p.name().to_string_lossy();
            self.detect_processes.iter().any(|proc| proc == &name)
        })
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Theme {
    pub name: String,
    pub backend: String,
    pub wallpaper: String,
    pub font_family: String,
    pub icon_theme: String,
    pub cursor_theme: String,
    pub colors: HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct State {
    pub active_backend: Option<String>,
    pub active_theme: Option<String>,
}

pub struct Paths {
    pub project_root: PathBuf,
    pub backends_dir: PathBuf,
    pub themes_dir: PathBuf,
    pub runtime_dir: PathBuf,
    pub generated_dir: PathBuf,
    pub state_path: PathBuf,
    pub hypr_dir: PathBuf,
    pub hypr_generated_dir: PathBuf,
}

impl Default for Paths {
    fn default() -> Self {
        Self::new()
    }
}

impl Paths {
    pub fn new() -> Self {
        let home = dirs::home_dir().expect("Could not find home directory");
        let project_root = home.join(".config/uhs");
        
        Paths {
            project_root: project_root.clone(),
            backends_dir: project_root.join("config/backends"),
            themes_dir: project_root.join("themes"),
            runtime_dir: project_root.join("runtime"),
            generated_dir: project_root.join("runtime/generated"),
            state_path: project_root.join("runtime/state.json"),
            hypr_dir: home.join(".config/hypr"),
            hypr_generated_dir: home.join(".config/hypr/generated"),
        }
    }

    pub fn ensure_dirs(&self) -> std::io::Result<()> {
        fs::create_dir_all(&self.backends_dir)?;
        fs::create_dir_all(&self.themes_dir)?;
        fs::create_dir_all(&self.generated_dir)?;
        fs::create_dir_all(&self.hypr_generated_dir)?;
        Ok(())
    }
}

pub fn load_backends(paths: &Paths) -> HashMap<String, Backend> {
    let mut backends = HashMap::new();
    if let Ok(entries) = fs::read_dir(&paths.backends_dir) {
        for entry in entries.flatten() {
            if entry.path().extension().and_then(|s| s.to_str()) == Some("json") {
                if let Ok(content) = fs::read_to_string(entry.path()) {
                    if let Ok(backend) = serde_json::from_str::<Backend>(&content) {
                        backends.insert(backend.name.clone(), backend);
                    }
                }
            }
        }
    }
    backends
}

pub fn load_themes(paths: &Paths) -> HashMap<String, Theme> {
    let mut themes = HashMap::new();
    if let Ok(entries) = fs::read_dir(&paths.themes_dir) {
        for entry in entries.flatten() {
            if entry.path().extension().and_then(|s| s.to_str()) == Some("json") {
                if let Ok(content) = fs::read_to_string(entry.path()) {
                    if let Ok(theme) = serde_json::from_str::<Theme>(&content) {
                        themes.insert(theme.name.clone(), theme);
                    }
                }
            }
        }
    }
    themes
}

pub fn load_state(paths: &Paths) -> State {
    if let Ok(content) = fs::read_to_string(&paths.state_path) {
        serde_json::from_str(&content).unwrap_or(State {
            active_backend: None,
            active_theme: None,
        })
    } else {
        State {
            active_backend: None,
            active_theme: None,
        }
    }
}

pub fn save_state(paths: &Paths, state: &State) -> std::io::Result<()> {
    if let Some(parent) = paths.state_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let content = serde_json::to_string_pretty(state)?;
    fs::write(&paths.state_path, content)
}

pub struct Sanitizer;

impl Sanitizer {
    pub fn rules() -> Vec<(&'static str, &'static str)> {
        vec![
            (r"(?m)^[ \t]*pseudotile[ \t]*=[ \t]*\w+[ \t]*$", "# removed in v0.55: pseudotile"),
            (r"(bind[a-z]*[ \t]*=[ \t]*.*),[ \t]*togglesplit[ \t]*$", "${1}, layoutmsg, togglesplit"),
            (r"idle_inhibit[ \t]+fullscreen[ \t]+true", "idle_inhibit fullscreen"),
        ]
    }

    pub fn sanitize_content(content: &str) -> String {
        let mut new_content = content.to_string();
        for (pattern, replacement) in Self::rules() {
            if let Ok(re) = Regex::new(pattern) {
                new_content = re.replace_all(&new_content, replacement).to_string();
            }
        }
        new_content
    }

    pub fn sanitize_file(path: &Path) -> bool {
        if let Ok(content) = fs::read_to_string(path) {
            let sanitized = Self::sanitize_content(&content);
            if content != sanitized {
                let _ = fs::write(path, sanitized);
                return true;
            }
        }
        false
    }

    pub fn run(verbose: bool) {
        let home = dirs::home_dir().expect("Home dir not found");
        let targets = vec![
            home.join(".config/hypr"),
            home.join(".local/share/hypr"),
            home.join(".config/profiles"),
        ];

        let mut count = 0;
        for target in targets {
            if target.exists() {
                for entry in WalkDir::new(target).into_iter().flatten() {
                    if entry.path().extension().and_then(|s| s.to_str()) == Some("conf") {
                        if Self::sanitize_file(entry.path()) {
                            if verbose {
                                println!("Sanitized: {:?}", entry.path());
                            }
                            count += 1;
                        }
                    }
                }
            }
        }
        if count > 0 {
            println!("Sanitized {} files.", count);
        }
    }
}

pub fn render_command(cmd: &str, paths: &Paths, backend: &Backend, theme: &Theme) -> String {
    cmd.replace("{project_root}", &paths.project_root.to_string_lossy())
       .replace("{runtime_dir}", &paths.runtime_dir.to_string_lossy())
       .replace("{generated_dir}", &paths.generated_dir.to_string_lossy())
       .replace("{user_home}", &dirs::home_dir().unwrap().to_string_lossy())
       .replace("{backend_root}", &backend.resolved_root().to_string_lossy())
       .replace("{backend_name}", &backend.name)
       .replace("{theme_name}", &theme.name)
}

pub fn run_shell(cmd: &str) -> std::process::Output {
    Command::new("sh")
        .arg("-c")
        .arg(cmd)
        .output()
        .expect("Failed to execute shell command")
}

pub fn export_theme(paths: &Paths, theme: &Theme) -> std::io::Result<()> {
    fs::create_dir_all(&paths.generated_dir)?;
    
    // JSON Export
    let json_content = serde_json::to_string_pretty(theme)?;
    fs::write(paths.generated_dir.join("current-theme.json"), json_content)?;

    // CSS Export
    let mut css_lines = vec![":root {".to_string()];
    let mut scss_lines = Vec::new();
    let mut env_lines = vec![
        format!("UHS_THEME_NAME={}", theme.name),
        format!("UHS_THEME_BACKEND={}", theme.backend),
        format!("UHS_WALLPAPER={}", theme.wallpaper),
        format!("UHS_FONT_FAMILY={}", theme.font_family),
        format!("UHS_ICON_THEME={}", theme.icon_theme),
        format!("UHS_CURSOR_THEME={}", theme.cursor_theme),
    ];
    let mut qml_lines = vec![
        "import QtQuick".to_string(),
        "".to_string(),
        "QtObject {".to_string(),
        format!("    readonly property string themeName: \"{}\"", theme.name),
        format!("    readonly property string backend: \"{}\"", theme.backend),
        format!("    readonly property string wallpaper: \"{}\"", theme.wallpaper),
        format!("    readonly property string fontFamily: \"{}\"", theme.font_family),
        format!("    readonly property string iconTheme: \"{}\"", theme.icon_theme),
        format!("    readonly property string cursorTheme: \"{}\"", theme.cursor_theme),
    ];

    for (key, value) in &theme.colors {
        css_lines.append(&mut vec![format!("  --{}: {};", key, value)]);
        scss_lines.append(&mut vec![format!("${}: {};", key, value)]);
        env_lines.append(&mut vec![format!("UHS_COLOR_{}={}", key.to_uppercase(), value)]);
        qml_lines.append(&mut vec![format!("    readonly property string {}: \"{}\"", key, value)]);
    }

    css_lines.push("}".to_string());
    qml_lines.push("}".to_string());

    fs::write(paths.generated_dir.join("current-theme.css"), css_lines.join("\n") + "\n")?;
    fs::write(paths.generated_dir.join("current-theme.scss"), scss_lines.join("\n") + "\n")?;
    fs::write(paths.generated_dir.join("current-theme.env"), env_lines.join("\n") + "\n")?;
    fs::write(paths.generated_dir.join("current-theme.qml"), qml_lines.join("\n") + "\n")?;

    // Ambxst specific Material 3 export
    let ambxst_cache = dirs::home_dir().unwrap().join(".cache/ambxst");
    fs::create_dir_all(&ambxst_cache)?;
    let mut m3_colors = HashMap::new();
    m3_colors.insert("background", theme.colors.get("background").cloned().unwrap_or("#000000".to_string()));
    m3_colors.insert("primary", theme.colors.get("accent").cloned().unwrap_or("#ffffff".to_string()));
    m3_colors.insert("onPrimary", theme.colors.get("background").cloned().unwrap_or("#000000".to_string()));
    m3_colors.insert("secondary", theme.colors.get("muted").cloned().unwrap_or("#888888".to_string()));
    m3_colors.insert("surface", theme.colors.get("surface").cloned().unwrap_or("#111111".to_string()));
    m3_colors.insert("onSurface", theme.colors.get("foreground").cloned().unwrap_or("#ffffff".to_string()));
    m3_colors.insert("error", theme.colors.get("urgent").cloned().unwrap_or("#ff0000".to_string()));
    
    fs::write(ambxst_cache.join("colors.json"), serde_json::to_string_pretty(&m3_colors)? + "\n")?;

    Ok(())
}

pub fn write_hypr_integration(paths: &Paths, backend: &Backend) -> std::io::Result<()> {
    fs::create_dir_all(&paths.hypr_generated_dir)?;

    // Core Config
    let mut core_lines = vec![
        "# Generated by Universal Hypr Shell (Rust)".to_string(),
        format!("# Active backend core: {}", backend.name),
        "$XDG_DATA_HOME = $HOME/.local/share".to_string(),
        "$XDG_CONFIG_HOME = $HOME/.config".to_string(),
        "".to_string(),
        "# hyprlang noerror true".to_string(),
        "source = $XDG_DATA_HOME/hypr/env.conf".to_string(),
        "source = $XDG_DATA_HOME/hypr/variables.conf".to_string(),
        "source = $XDG_DATA_HOME/hypr/defaults.conf".to_string(),
        "source = $XDG_CONFIG_HOME/hypr/workflows.conf".to_string(),
        "source = $XDG_DATA_HOME/hypr/finale.conf".to_string(),
        "# hyprlang noerror false".to_string(),
    ];
    if backend.name == "hyde" {
        core_lines.push("source = $XDG_DATA_HOME/hypr/dynamic.conf".to_string());
    }
    fs::write(paths.hypr_generated_dir.join("uhs-core.conf"), core_lines.join("\n") + "\n")?;

    // Startup Config
    let mut startup_lines = vec![
        "# Generated by Universal Hypr Shell (Rust)".to_string(),
        format!("# Active backend startup: {}", backend.name),
        "exec-once = dbus-update-activation-environment --systemd --all".to_string(),
        "exec-once = dbus-update-activation-environment --systemd WAYLAND_DISPLAY XDG_CURRENT_DESKTOP XDG_SESSION_TYPE XDG_SESSION_DESKTOP XDG_CONFIG_HOME QT_QPA_PLATFORMTHEME".to_string(),
        "exec-once = systemctl --user import-environment WAYLAND_DISPLAY XDG_CURRENT_DESKTOP XDG_SESSION_TYPE XDG_SESSION_DESKTOP XDG_CONFIG_HOME QT_QPA_PLATFORMTHEME".to_string(),
        "exec-once = sh -lc '[ -x /usr/lib/hyprpolkitagent/hyprpolkitagent ] && /usr/lib/hyprpolkitagent/hyprpolkitagent || true'".to_string(),
        "exec-once = hyprctl setcursor $CURSOR_THEME $CURSOR_SIZE".to_string(),
    ];

    if backend.name != "hyde" {
        startup_lines.append(&mut vec![
            "# Disable HyDE stack".to_string(),
            "exec-once = systemctl --user stop hyde-config.service hyde-ipc.service 2>/dev/null || true".to_string(),
            "exec-once = pkill -x waybar || true".to_string(),
            "exec-once = pkill -x eww || true".to_string(),
            "exec-once = pkill -x rofi || true".to_string(),
            "exec-once = pkill -x swaync || true".to_string(),
            "exec-once = pkill -x dunst || true".to_string(),
            "exec-once = pkill -x mako || true".to_string(),
        ]);
    }

    let backend_startup = match backend.name.as_str() {
        "hyde" => vec![
            "exec-once = hyde-shell resetxdgportal.sh",
            "exec-once = sh -lc 'systemctl --user start hyde-config.service hyde-ipc.service 2>/dev/null || true; hydectl reload'",
        ],
        "whisker" => vec![
            "exec-once = whisker shell",
            "exec-once = wl-paste --watch bash -c 'cliphist store && whisker ipc cliphist update'",
        ],
        "noctalia" => vec!["exec-once = noctalia-shellctl shell"],
        "ambxst" => vec!["exec-once = sh -lc \"$HOME/Ambxst/cli.sh &\""],
        _ => vec![],
    };
    startup_lines.extend(backend_startup.iter().map(|s| s.to_string()));
    fs::write(paths.hypr_generated_dir.join("uhs-startup.conf"), startup_lines.join("\n") + "\n")?;

    // Keybindings & Windowrules
    let mut key_lines = vec![
        "# Generated by Universal Hypr Shell (Rust)".to_string(),
        format!("# Active backend: {}", backend.name),
    ];
    if !backend.hypr_keybindings.is_empty() {
        key_lines.push(format!("source = {}", backend.resolved_hypr_keybindings().display()));
    }
    fs::write(paths.hypr_generated_dir.join("uhs-keybindings.conf"), key_lines.join("\n") + "\n")?;

    let mut rule_lines = vec![
        "# Generated by Universal Hypr Shell (Rust)".to_string(),
        format!("# Active backend: {}", backend.name),
    ];
    if !backend.hypr_windowrules.is_empty() {
        rule_lines.push(format!("source = {}", backend.resolved_hypr_windowrules().display()));
    }
    fs::write(paths.hypr_generated_dir.join("uhs-windowrules.conf"), rule_lines.join("\n") + "\n")?;

    Ok(())
}

pub fn switch_to(
    paths: &Paths,
    theme_name: &str,
    dry_run: bool,
    verbose: bool,
    stop_other_stacks: bool,
) -> Result<(), String> {
    let backends = load_backends(paths);
    let themes = load_themes(paths);
    let mut state = load_state(paths);
    let mut sys = System::new();

    let theme = themes.get(theme_name).ok_or_else(|| format!("Unknown theme: {}", theme_name))?;
    let backend = backends.get(&theme.backend).ok_or_else(|| format!("Theme references unknown backend: {}", theme.backend))?;

    // Check requirements
    for cmd in &backend.required_commands {
        if which::which(cmd).is_err() {
            return Err(format!("Backend {} is missing required command: {}", backend.name, cmd));
        }
    }

    if !dry_run {
        Sanitizer::run(verbose);
        export_theme(paths, theme).map_err(|e| e.to_string())?;
        write_hypr_integration(paths, backend).map_err(|e| e.to_string())?;
    }

    // Identify which backends need stopping
    let mut to_stop = Vec::new();
    if stop_other_stacks {
        for other in backends.values() {
            if other.name != backend.name && other.is_running(&mut sys) {
                to_stop.push(other);
            }
        }
    }

    // Execute stops for other backends
    for other in to_stop {
        for cmd in &other.stop_commands {
            let rendered = render_command(cmd, paths, other, theme);
            if verbose { println!("stop (other): {}", rendered); }
            if !dry_run { run_shell(&rendered); }
        }
    }

    // Always stop and start the target backend to ensure it picks up the new theme/config
    for cmd in &backend.stop_commands {
        let rendered = render_command(cmd, paths, backend, theme);
        if verbose { println!("stop (target): {}", rendered); }
        if !dry_run { run_shell(&rendered); }
    }

    for cmd in &backend.start_commands {
        let rendered = render_command(cmd, paths, backend, theme);
        if verbose { println!("start (target): {}", rendered); }
        if !dry_run { run_shell(&rendered); }
    }

    if !dry_run {
        if which::which("hyprctl").is_ok() {
            run_shell("hyprctl reload");
        }
        state.active_backend = Some(backend.name.clone());
        state.active_theme = Some(theme.name.clone());
        save_state(paths, &state).map_err(|e| e.to_string())?;
        println!("Switched to theme={} backend={}", theme.name, backend.name);
    } else {
        println!("Dry-run complete for theme={} backend={}", theme.name, backend.name);
    }

    Ok(())
}
