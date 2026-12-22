//! Host lifecycle for Standard Shell Mode.
//!
//! AURA runs as a normal application next to `explorer.exe`. The shell registry
//! value stays untouched, so Explorer is always the fallback.

use aura_config::{LoadStatus, PerformancePreference, ThemePreference};
use aura_ui::profile::PerformanceProfile;
use aura_ui::theme::{Theme, ThemeMode};

use crate::{logging, window, VERSION};

pub struct LaunchOptions {
    pub from_startup: bool,
    pub smoke_test_seconds: Option<u64>,
    pub bench_seconds: Option<u64>,
}

/// Start the host: config, logging, diagnostics, single instance, DPI, window,
/// GPU renderer (or GDI fallback), message loop.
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

    // Visual settings (M2): theme and performance profile.
    // Auto theme = dark for now. Auto profile = Balanced.
    let theme_mode = match config.theme {
        ThemePreference::Auto => ThemeMode::Dark,
        ThemePreference::Dark => ThemeMode::Dark,
        ThemePreference::Light => ThemeMode::Light,
    };
    let theme = Theme::for_mode(theme_mode);
    let profile = match config.performance_profile {
        PerformancePreference::Auto => PerformanceProfile::DEFAULT,
        PerformancePreference::High => PerformanceProfile::High,
        PerformancePreference::Balanced => PerformanceProfile::Balanced,
        PerformancePreference::BatterySaver => PerformanceProfile::BatterySaver,
    };
    tracing::info!(
        target: "ui",
        theme = theme_mode.as_str(),
        theme_setting = config.theme.as_str(),
        profile = profile.name(),
        profile_setting = config.performance_profile.as_str(),
        reduced_transparency = config.reduced_transparency,
        "visual settings"
    );

    let mut lines = vec![
        format!("AURA shell host {VERSION}"),
        "Standard Shell Mode - runs next to explorer.exe".to_string(),
        format!(
            "config v{}  |  mode preference: {}",
            config.config_version,
            config.mode_preference.as_str()
        ),
        format!("theme: {}  |  profile: {}", theme_mode.as_str(), profile.name()),
    ];
    if config.exit_on_escape {
        lines.push("Press Esc to close this window.".to_string());
    }
    window::set_paint_lines(lines);

    // M3: real Start Menu app names for the Home grid and App Drawer.
    let apps = crate::apps::discover();
    tracing::info!(target: "apps", count = apps.len(), "start menu apps found");
    window::set_apps(apps);

    let host = window::create()?;

    let vsync = options.bench_seconds.is_none();
    let gpu_ready = window::enable_gpu(
        host.hwnd,
        theme,
        profile,
        config.reduced_transparency,
        vsync,
    );
    if !gpu_ready {
        tracing::warn!(
            target: "render",
            "GPU renderer not available; using the GDI fallback paint path"
        );
    }

    if let Some(seconds) = options.bench_seconds {
        if gpu_ready {
            match window::run_benchmark(seconds) {
                Some(stats) => {
                    let line = format!(
                        "AURA render benchmark: frames={} time={:.2}s fps={:.1} avg={:.2}ms p95={:.2}ms max={:.2}ms",
                        stats.frames,
                        stats.seconds,
                        stats.fps,
                        stats.avg_frame_ms,
                        stats.p95_frame_ms,
                        stats.max_frame_ms
                    );
                    tracing::info!(
                        target: "bench",
                        frames = stats.frames,
                        seconds = stats.seconds,
                        fps = stats.fps,
                        avg_frame_ms = stats.avg_frame_ms,
                        p95_frame_ms = stats.p95_frame_ms,
                        max_frame_ms = stats.max_frame_ms,
                        profile = profile.name(),
                        "benchmark result"
                    );
                    println!("{line}");
                }
                None => {
                    tracing::warn!(target: "bench", "benchmark could not render frames");
                }
            }
        } else {
            tracing::warn!(target: "bench", "benchmark skipped: no GPU renderer");
        }
        window::close(host.hwnd);
    } else if gpu_ready {
        window::start_reveal_timer(host.hwnd);
    }

    let exit_code = window::run_message_loop(host.hwnd, options.smoke_test_seconds);
    tracing::info!(target: "app", exit_code, "AURA shell host stopped");

    drop(instance);
    drop(log_guard);
    Ok(exit_code.clamp(0, 255) as u8)
}
