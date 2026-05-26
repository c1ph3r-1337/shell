use clap::{Parser, Subcommand};
use colored::*;
use std::process;
use uhs_core::*;

#[derive(Parser)]
#[command(name = "uhs")]
#[command(about = "Universal Hypr Shell manager (Rust)", long_about = None)]
struct Cli {
    #[arg(short, long)]
    verbose: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Check for missing requirements
    Doctor,
    /// List available backends
    ListBackends,
    /// List available themes
    ListThemes,
    /// Show current status
    Status,
    /// Switch to a theme
    Switch {
        theme: String,
        #[arg(long)]
        apply: bool,
        #[arg(long)]
        dry_run: bool,
        #[arg(long, default_value_t = true)]
        stop_other_stacks: bool,
    },
    /// Restore last active theme
    Restore {
        #[arg(long)]
        apply: bool,
        #[arg(long)]
        dry_run: bool,
        #[arg(long, default_value_t = true)]
        stop_other_stacks: bool,
    },
    /// Reload a specific backend
    ReloadBackend {
        backend: String,
        #[arg(long)]
        apply: bool,
        #[arg(long)]
        dry_run: bool,
    },
    /// Run configuration sanitizer
    FixConfigs,
}

fn main() {
    let cli = Cli::parse();
    let paths = Paths::new();

    match &cli.command {
        Commands::Doctor => {
            let backends = load_backends(&paths);
            let mut failed = false;
            for backend in backends.values() {
                println!("Checking backend: {}", backend.name.cyan());
                for cmd in &backend.required_commands {
                    if which::which(cmd).is_ok() {
                        println!("  {} {}", "✔".green(), cmd);
                    } else {
                        println!("  {} {}", "✘".red(), cmd);
                        failed = true;
                    }
                }
            }
            if failed { process::exit(1); }
        }
        Commands::ListBackends => {
            for backend in load_backends(&paths).values() {
                println!("{}\t{}\t{}", backend.name, backend.framework, backend.resolved_root().display());
            }
        }
        Commands::ListThemes => {
            for theme in load_themes(&paths).values() {
                println!("{}\t{}\t{}", theme.name, theme.backend, theme.wallpaper);
            }
        }
        Commands::Status => {
            let state = load_state(&paths);
            let backends = load_backends(&paths);
            let mut sys = sysinfo::System::new();
            
            println!("{}", "Universal Hypr Shell Status".bold().underline());
            println!("Active Backend: {}", state.active_backend.unwrap_or_else(|| "None".to_string()).yellow());
            println!("Active Theme:   {}", state.active_theme.unwrap_or_else(|| "None".to_string()).yellow());
            println!("\nBackends:");
            for backend in backends.values() {
                let status = if backend.is_running(&mut sys) { "RUNNING".green() } else { "STOPPED".red() };
                println!("  {:<15} [{}]", backend.name, status);
            }
        }
        Commands::Switch { theme, dry_run, stop_other_stacks, .. } => {
            if let Err(e) = switch_to(&paths, theme, *dry_run, cli.verbose, *stop_other_stacks) {
                eprintln!("{}: {}", "Error".red().bold(), e);
                process::exit(1);
            }
        }
        Commands::Restore { dry_run, stop_other_stacks, .. } => {
            let state = load_state(&paths);
            if let Some(theme) = state.active_theme {
                if let Err(e) = switch_to(&paths, &theme, *dry_run, cli.verbose, *stop_other_stacks) {
                    eprintln!("{}: {}", "Error".red().bold(), e);
                    process::exit(1);
                }
            } else {
                println!("No active theme recorded; nothing to restore.");
            }
        }
        Commands::ReloadBackend { backend: name, dry_run, .. } => {
            let backends = load_backends(&paths);
            let themes = load_themes(&paths);
            let state = load_state(&paths);
            
            if let Some(backend) = backends.get(name) {
                let theme = state.active_theme.and_then(|t| themes.get(&t));
                if let Some(theme) = theme {
                    for cmd in &backend.reload_commands {
                        let rendered = render_command(cmd, &paths, backend, theme);
                        if cli.verbose { println!("reload: {}", rendered); }
                        if !dry_run { run_shell(&rendered); }
                    }
                    println!("Reloaded backend: {}", name.cyan());
                } else {
                    println!("No active theme; cannot reload backend with theme context.");
                }
            } else {
                eprintln!("{}: Unknown backend {}", "Error".red().bold(), name);
                process::exit(1);
            }
        }
        Commands::FixConfigs => {
            Sanitizer::run(cli.verbose);
        }
    }
}
