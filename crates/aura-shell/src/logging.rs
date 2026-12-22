//! Structured logging and crash diagnostics.
//!
//! Logs go to `%LOCALAPPDATA%\AURA\logs\aura-shell.log` (2 MiB rotation) and
//! to stderr. A panic hook writes a crash report to the same folder.

use std::fs::{self, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

use aura_config::LogLevel;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::fmt;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

const MAX_LOG_BYTES: u64 = 2 * 1024 * 1024;
const LOG_FILE_NAME: &str = "aura-shell.log";
const OLD_LOG_FILE_NAME: &str = "aura-shell.old.log";

/// Keeps the non-blocking log writer alive. It flushes on drop.
pub struct LogGuard {
    _worker: Option<tracing_appender::non_blocking::WorkerGuard>,
    pub path: PathBuf,
}

/// Set up the file and stderr log layers.
pub fn init(log_dir: &Path, level: LogLevel) -> io::Result<LogGuard> {
    fs::create_dir_all(log_dir)?;
    rotate(log_dir)?;

    let path = log_dir.join(LOG_FILE_NAME);
    let file = OpenOptions::new().create(true).append(true).open(&path)?;
    let (writer, worker) = tracing_appender::non_blocking(file);

    let filter = LevelFilter::from_level(to_tracing_level(level));
    tracing_subscriber::registry()
        .with(filter)
        .with(
            fmt::layer()
                .with_writer(writer)
                .with_ansi(false)
                .with_target(true),
        )
        .with(fmt::layer().with_writer(std::io::stderr).with_ansi(false))
        .try_init()
        .map_err(|err| io::Error::other(format!("logging init failed: {err}")))?;

    Ok(LogGuard {
        _worker: Some(worker),
        path,
    })
}

/// Write a crash report file on panic, then log and print the panic.
pub fn install_panic_hook(log_dir: PathBuf) {
    std::panic::set_hook(Box::new(move |info| {
        let payload = if let Some(text) = info.payload().downcast_ref::<&str>() {
            (*text).to_string()
        } else if let Some(text) = info.payload().downcast_ref::<String>() {
            text.clone()
        } else {
            "unknown panic payload".to_string()
        };
        let location = info
            .location()
            .map(|loc| format!("{}:{}:{}", loc.file(), loc.line(), loc.column()))
            .unwrap_or_else(|| "unknown location".to_string());
        let thread = std::thread::current()
            .name()
            .unwrap_or("unnamed")
            .to_string();
        let backtrace = std::backtrace::Backtrace::force_capture();
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let report_path = log_dir.join(format!("crash-{stamp}.log"));
        let report = format!(
            "AURA shell crash report\n\
             time (unix): {stamp}\n\
             location: {location}\n\
             thread: {thread}\n\
             message: {payload}\n\
             \n\
             backtrace:\n{backtrace}\n"
        );
        let _ = fs::write(&report_path, report);
        tracing::error!(
            target: "crash",
            %location,
            %thread,
            message = %payload,
            crash_report = %report_path.display(),
            "panic"
        );
        eprintln!(
            "aura-shell crash: {payload} at {location}. Report: {}",
            report_path.display()
        );
    }));
}

fn rotate(log_dir: &Path) -> io::Result<()> {
    let path = log_dir.join(LOG_FILE_NAME);
    match fs::metadata(&path) {
        Ok(meta) if meta.len() >= MAX_LOG_BYTES => {
            let old = log_dir.join(OLD_LOG_FILE_NAME);
            if old.exists() {
                fs::remove_file(&old)?;
            }
            fs::rename(&path, &old)?;
        }
        _ => {}
    }
    Ok(())
}

fn to_tracing_level(level: LogLevel) -> tracing::Level {
    match level {
        LogLevel::Error => tracing::Level::ERROR,
        LogLevel::Warn => tracing::Level::WARN,
        LogLevel::Info => tracing::Level::INFO,
        LogLevel::Debug => tracing::Level::DEBUG,
        LogLevel::Trace => tracing::Level::TRACE,
    }
}
