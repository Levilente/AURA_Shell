//! Host lifecycle for Standard Shell Mode.
//!
//! AURA runs as a normal application next to `explorer.exe`. The shell registry
//! value stays untouched, so Explorer is always the fallback.

use aura_config::{LoadStatus, ModePreference};

use crate::{logging, window, VERSION};

pub struct LaunchOptions {
    pub from_startup: bool,
    pub smoke_test_seconds: Option<u64>,
}

/// Start the host: config, logging, diagnostics, single instance, DPI, window, loop.
pub fn run_host(options: LaunchOptions) -> Result<u8, Box<dyn std::error::Error>> {
    let data_dir = aura_config::app_data_dir()?;
    let config_path = data_dir.join("config.toml");
    let log_dir = data_dir.join("logs");

    // Load the config first, so the configured log level applies from the first log line.
    let loaded = aura_config::load(&config_path)?;
    let config = loaded.config.clone();

    let log_guard = logging::init(&log_dir, config.log_level)?;
    logging::install_panic_hook(log_dir.clone());

    tracing::info!(
        target: "app",
        version = VERSION,
        pid = std::process::id(),
        from_startup = options.from_startup,
        shell_mode = "standard",
        explorer_fallback = true,
        config_path = %loaded.path.display(),
        config_status = loaded.status.as_str(),
        log_file = %log_guard.path.display(),
        "AURA shell host starting"
    );
    tracing::info!(
        target: "app",
        "Standard Shell Mode: running next to explorer.exe; Winlogon\\Shell is not changed"
    );
    if let LoadStatus::Migrated { from } = loaded.status {
        tracing::info!(
            target: "config",
            from,
            to = aura_config::CURRENT_CONFIG_VERSION,
            "config migrated; old file kept as backup"
        );
    }

    // Only one host process at a time.
    let instance = match aura_platform::single_instance::SingleInstance::acquire("Local\\AuraShellHost")? {
        Some(instance) => instance,
        None => {
            tracing::warn!(
                target: "app",
                "another AURA shell host is already running; this instance exits"
            );
            return Ok(0);
        }
    };

    let dpi_ok = aura_platform::dpi::enable_per_monitor_v2();
    tracing::info!(
        target: "app",
        per_monitor_dpi_v2 = dpi_ok,
        "dpi awareness requested"
    );

    if !config.exit_on_escape {
        window::set_exit_on_escape(false);
    }

    let mut lines = vec![
        format!("AURA shell host {VERSION}"),
        "Standard Shell Mode - runs next to explorer.exe".to_string(),
        format!(
            "config v{}  |  mode preference: {}",
            config.config_version,
            mode_label(config.mode_preference)
        ),
        "M1 host window. The visual engine starts in M2.".to_string(),
    ];
    if config.exit_on_escape {
        lines.push("Press Esc to close this window.".to_string());
    }
    window::set_paint_lines(lines);

    let host = window::create()?;

    let exit_code = window::run_message_loop(host.hwnd, options.smoke_test_seconds);
    tracing::info!(target: "app", exit_code, "AURA shell host stopped");

    drop(instance);
    drop(log_guard);
    Ok(exit_code.clamp(0, 255) as u8)
}

fn mode_label(mode: ModePreference) -> &'static str {
    mode.as_str()
}
