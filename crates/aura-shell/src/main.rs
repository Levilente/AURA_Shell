//! AURA shell host (M1 + M2).
//!
//! Standard Shell Mode only: AURA runs as a normal application next to
//! `explorer.exe`. No shell registry value is changed. Explorer stays as the
//! fallback.
//!
//! Commands:
//!   aura-shell                     run the Standard Shell Mode host window
//!   aura-shell --startup           same, launched by the sign-in Run entry
//!   aura-shell --smoke-test [s]    open the host, close after s seconds (default 3)
//!   aura-shell --bench [s]         render benchmark, then close (default 5, 1-30 s)
//!   aura-shell --install-startup   add the per-user Run entry (HKCU, no admin)
//!   aura-shell --uninstall-startup
//!   aura-shell --startup-status
//!   aura-shell --version | --help

mod app;
mod apps;
mod logging;
mod window;

use std::process::ExitCode;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone)]
pub enum Command {
    Run { startup: bool },
    SmokeTest { seconds: u64 },
    Bench { seconds: u64 },
    InstallStartup,
    UninstallStartup,
    StartupStatus,
    Help,
    Version,
}

fn parse_args(args: &[String]) -> Result<Command, String> {
    match args.first().map(String::as_str) {
        None => Ok(Command::Run { startup: false }),
        Some("--startup") => Ok(Command::Run { startup: true }),
        Some("--smoke-test") => {
            let seconds = match args.get(1) {
                None => 3,
                Some(value) => value
                    .parse::<u64>()
                    .map_err(|_| format!("bad --smoke-test value: {value}"))?,
            };
            if !(1..=60).contains(&seconds) {
                return Err("--smoke-test seconds must be between 1 and 60".into());
            }
            Ok(Command::SmokeTest { seconds })
        }
        Some("--bench") => {
            let seconds = match args.get(1) {
                None => 5,
                Some(value) => value
                    .parse::<u64>()
                    .map_err(|_| format!("bad --bench value: {value}"))?,
            };
            if !(1..=30).contains(&seconds) {
                return Err("--bench seconds must be between 1 and 30".into());
            }
            Ok(Command::Bench { seconds })
        }
        Some("--install-startup") => Ok(Command::InstallStartup),
        Some("--uninstall-startup") => Ok(Command::UninstallStartup),
        Some("--startup-status") => Ok(Command::StartupStatus),
        Some("--version") | Some("-V") => Ok(Command::Version),
        Some("--help") | Some("-h") => Ok(Command::Help),
        Some(other) => Err(format!("unknown argument: {other}")),
    }
}

fn help() -> String {
    format!(
        "aura-shell {VERSION} - AURA shell host (Standard Shell Mode)\n\
         \n\
         AURA runs as a normal app next to explorer.exe. It does not change the\n\
         Windows shell registry value. Explorer stays as the fallback.\n\
         \n\
         Usage:\n\
         \x20 aura-shell                     run the host window (Esc closes it)\n\
         \x20 aura-shell --startup           same, launched by the sign-in Run entry\n\
         \x20 aura-shell --smoke-test [s]    open the host, close after s seconds (default 3)\n\
         \x20 aura-shell --bench [s]         render benchmark, then close (default 5, 1-30 s)\n\
         \x20 aura-shell --install-startup   add the per-user Run entry (HKCU, no admin)\n\
         \x20 aura-shell --uninstall-startup remove the per-user Run entry\n\
         \x20 aura-shell --startup-status    show the per-user Run entry\n\
         \x20 aura-shell --version | --help\n\
         \n\
         Data:\n\
         \x20 config: %LOCALAPPDATA%\\AURA\\config.toml\n\
         \x20 logs:   %LOCALAPPDATA%\\AURA\\logs\\aura-shell.log\n"
    )
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = match parse_args(&args) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("aura-shell: {message}\n");
            eprintln!("{}", help());
            return ExitCode::from(2);
        }
    };

    match run(command) {
        Ok(code) => ExitCode::from(code),
        Err(err) => {
            eprintln!("aura-shell: error: {err}");
            ExitCode::from(1)
        }
    }
}

fn run(command: Command) -> Result<u8, Box<dyn std::error::Error>> {
    match command {
        Command::Help => {
            println!("{}", help());
            Ok(0)
        }
        Command::Version => {
            println!("aura-shell {VERSION}");
            Ok(0)
        }
        Command::InstallStartup => {
            let exe = std::env::current_exe()?;
            let command_line = aura_platform::startup::install(&exe)?;
            println!(
                "startup entry installed: HKCU\\{} [{}] = {}",
                aura_platform::startup::RUN_KEY_PATH,
                aura_platform::startup::RUN_VALUE_NAME,
                command_line
            );
            Ok(0)
        }
        Command::UninstallStartup => {
            let removed = aura_platform::startup::uninstall()?;
            if removed {
                println!("startup entry removed");
            } else {
                println!("no startup entry to remove");
            }
            Ok(0)
        }
        Command::StartupStatus => {
            match aura_platform::startup::status()? {
                Some(value) => println!("startup entry: {value}"),
                None => println!("no startup entry"),
            }
            Ok(0)
        }
        Command::Run { startup } => app::run_host(app::LaunchOptions {
            from_startup: startup,
            smoke_test_seconds: None,
            bench_seconds: None,
        }),
        Command::SmokeTest { seconds } => app::run_host(app::LaunchOptions {
            from_startup: false,
            smoke_test_seconds: Some(seconds),
            bench_seconds: None,
        }),
        Command::Bench { seconds } => app::run_host(app::LaunchOptions {
            from_startup: false,
            smoke_test_seconds: None,
            bench_seconds: Some(seconds),
        }),
    }
}
