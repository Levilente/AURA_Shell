//! Versioned configuration for AURA.
//!
//! The config file lives in `%LOCALAPPDATA%\AURA\config.toml`.
//! Every file carries a `config_version`.
//!
//! Load rules:
//! - Missing file: write the defaults and report `Created`.
//! - Older version: back up the file to `config.toml.bak-v<old>`, migrate, save,
//!   and report `Migrated { from }`.
//! - Current version: load and validate.
//! - Newer version: reject. Never overwrite a file from a newer build.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The config schema version this build writes and understands.
pub const CURRENT_CONFIG_VERSION: u32 = 2;

/// Sub-folder name under `%LOCALAPPDATA%`.
pub const APP_DIR_NAME: &str = "AURA";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Error,
    Warn,
    #[default]
    Info,
    Debug,
    Trace,
}

impl LogLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            LogLevel::Error => "error",
            LogLevel::Warn => "warn",
            LogLevel::Info => "info",
            LogLevel::Debug => "debug",
            LogLevel::Trace => "trace",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ModePreference {
    #[default]
    Auto,
    Tablet,
    Desktop,
    Manual,
}

impl ModePreference {
    pub fn as_str(self) -> &'static str {
        match self {
            ModePreference::Auto => "auto",
            ModePreference::Tablet => "tablet",
            ModePreference::Desktop => "desktop",
            ModePreference::Manual => "manual",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThemePreference {
    #[default]
    Auto,
    Dark,
    Light,
}

impl ThemePreference {
    pub fn as_str(self) -> &'static str {
        match self {
            ThemePreference::Auto => "auto",
            ThemePreference::Dark => "dark",
            ThemePreference::Light => "light",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PerformancePreference {
    #[default]
    Auto,
    High,
    Balanced,
    BatterySaver,
}

impl PerformancePreference {
    pub fn as_str(self) -> &'static str {
        match self {
            PerformancePreference::Auto => "auto",
            PerformancePreference::High => "high",
            PerformancePreference::Balanced => "balanced",
            PerformancePreference::BatterySaver => "battery_saver",
        }
    }
}

/// User configuration. Missing fields take the default value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub config_version: u32,
    pub log_level: LogLevel,
    pub mode_preference: ModePreference,
    /// Wait time before a Type Cover attach or detach counts (masterplan: about 1.5 s).
    pub switch_debounce_ms: u32,
    /// Dev and test switch: Esc closes the host window. The real shell ignores Esc.
    pub exit_on_escape: bool,
    /// Added in schema version 2.
    pub theme: ThemePreference,
    /// Added in schema version 2.
    pub performance_profile: PerformancePreference,
    /// Accessibility: no backdrop blur, opaque glass. Added in schema version 2.
    pub reduced_transparency: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            config_version: CURRENT_CONFIG_VERSION,
            log_level: LogLevel::Info,
            mode_preference: ModePreference::Auto,
            switch_debounce_ms: 1500,
            exit_on_escape: true,
            theme: ThemePreference::Auto,
            performance_profile: PerformancePreference::Auto,
            reduced_transparency: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadStatus {
    Created,
    Loaded,
    Migrated { from: u32 },
}

impl LoadStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            LoadStatus::Created => "created",
            LoadStatus::Loaded => "loaded",
            LoadStatus::Migrated { .. } => "migrated",
        }
    }
}

#[derive(Debug, Clone)]
pub struct LoadedConfig {
    pub config: Config,
    pub status: LoadStatus,
    pub path: PathBuf,
}

#[derive(Debug)]
pub enum ConfigError {
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    Parse {
        path: PathBuf,
        source: toml::de::Error,
    },
    Serialize(toml::ser::Error),
    Invalid {
        field: &'static str,
        reason: String,
    },
    BadVersionValue,
    NewerVersion {
        found: u32,
        supported: u32,
    },
    NoLocalAppData,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Io { path, source } => {
                write!(f, "config I/O error at {}: {source}", path.display())
            }
            ConfigError::Parse { path, source } => {
                write!(f, "config parse error at {}: {source}", path.display())
            }
            ConfigError::Serialize(source) => write!(f, "config serialize error: {source}"),
            ConfigError::Invalid { field, reason } => {
                write!(f, "invalid config field `{field}`: {reason}")
            }
            ConfigError::BadVersionValue => {
                write!(f, "`config_version` must be a whole number")
            }
            ConfigError::NewerVersion { found, supported } => write!(
                f,
                "config version {found} is newer than this build supports ({supported}); \
                 update AURA instead of overwriting the file"
            ),
            ConfigError::NoLocalAppData => {
                write!(f, "LOCALAPPDATA is not set; cannot locate the AURA data folder")
            }
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ConfigError::Io { source, .. } => Some(source),
            ConfigError::Parse { source, .. } => Some(source),
            ConfigError::Serialize(source) => Some(source),
            _ => None,
        }
    }
}

/// `%LOCALAPPDATA%\AURA`
pub fn app_data_dir() -> Result<PathBuf, ConfigError> {
    match std::env::var_os("LOCALAPPDATA") {
        Some(value) if !value.is_empty() => Ok(PathBuf::from(value).join(APP_DIR_NAME)),
        _ => Err(ConfigError::NoLocalAppData),
    }
}

/// `%LOCALAPPDATA%\AURA\config.toml`
pub fn default_config_path() -> Result<PathBuf, ConfigError> {
    Ok(app_data_dir()?.join("config.toml"))
}

/// Check the values that code relies on. Bad values are rejected, not silently fixed.
pub fn validate(config: &Config) -> Result<(), ConfigError> {
    if config.config_version != CURRENT_CONFIG_VERSION {
        return Err(ConfigError::Invalid {
            field: "config_version",
            reason: format!(
                "expected {CURRENT_CONFIG_VERSION}, found {}",
                config.config_version
            ),
        });
    }
    if !(250..=10_000).contains(&config.switch_debounce_ms) {
        return Err(ConfigError::Invalid {
            field: "switch_debounce_ms",
            reason: format!(
                "must be between 250 and 10000, found {}",
                config.switch_debounce_ms
            ),
        });
    }
    Ok(())
}

/// Load, migrate if needed, and validate the config file at `path`.
pub fn load(path: &Path) -> Result<LoadedConfig, ConfigError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            let config = Config::default();
            save(path, &config)?;
            return Ok(LoadedConfig {
                config,
                status: LoadStatus::Created,
                path: path.to_path_buf(),
            });
        }
        Err(source) => {
            return Err(ConfigError::Io {
                path: path.to_path_buf(),
                source,
            })
        }
    };

    let mut table: toml::Table = text.parse().map_err(|source| ConfigError::Parse {
        path: path.to_path_buf(),
        source,
    })?;

    // A file without `config_version` is a legacy version 0 file.
    let found = match table.get("config_version") {
        None => 0,
        Some(value) => {
            let number = value.as_integer().ok_or(ConfigError::BadVersionValue)?;
            u32::try_from(number).map_err(|_| ConfigError::BadVersionValue)?
        }
    };

    if found > CURRENT_CONFIG_VERSION {
        return Err(ConfigError::NewerVersion {
            found,
            supported: CURRENT_CONFIG_VERSION,
        });
    }

    if found < CURRENT_CONFIG_VERSION {
        let backup = backup_path(path, found);
        fs::write(&backup, &text).map_err(|source| ConfigError::Io {
            path: backup.clone(),
            source,
        })?;

        let mut version = found;
        while version < CURRENT_CONFIG_VERSION {
            migrate_step(&mut table, version)?;
            version += 1;
        }

        let config = config_from_table(path, table)?;
        validate(&config)?;
        save(path, &config)?;
        return Ok(LoadedConfig {
            config,
            status: LoadStatus::Migrated { from: found },
            path: path.to_path_buf(),
        });
    }

    let config = config_from_table(path, table)?;
    validate(&config)?;
    Ok(LoadedConfig {
        config,
        status: LoadStatus::Loaded,
        path: path.to_path_buf(),
    })
}

/// Write the config as `config.toml`. Writes to a temp file first, then replaces.
pub fn save(path: &Path, config: &Config) -> Result<(), ConfigError> {
    validate(config)?;
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|source| ConfigError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
    }
    let text = toml::to_string_pretty(config).map_err(ConfigError::Serialize)?;
    let tmp = temp_path(path);
    fs::write(&tmp, &text).map_err(|source| ConfigError::Io {
        path: tmp.clone(),
        source,
    })?;
    fs::rename(&tmp, path).map_err(|source| ConfigError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(())
}

fn config_from_table(path: &Path, table: toml::Table) -> Result<Config, ConfigError> {
    toml::Value::Table(table)
        .try_into()
        .map_err(|source| ConfigError::Parse {
            path: path.to_path_buf(),
            source,
        })
}

/// One schema step. Add a new arm for each future version bump.
fn migrate_step(table: &mut toml::Table, from: u32) -> Result<(), ConfigError> {
    match from {
        // Version 0 was the early unversioned file. Only the schema number was missing.
        // Missing fields take their defaults during deserialization.
        0 => {
            table.insert("config_version".into(), toml::Value::Integer(1));
            Ok(())
        }
        // Version 1 -> 2: added theme, performance_profile, reduced_transparency.
        // Missing fields take their defaults during deserialization.
        1 => {
            table.insert("config_version".into(), toml::Value::Integer(2));
            Ok(())
        }
        other => Err(ConfigError::Invalid {
            field: "config_version",
            reason: format!("no migration path from version {other}"),
        }),
    }
}

fn backup_path(path: &Path, version: u32) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|s| s.to_os_string())
        .unwrap_or_default();
    name.push(format!(".bak-v{version}"));
    path.with_file_name(name)
}

fn temp_path(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|s| s.to_os_string())
        .unwrap_or_default();
    name.push(".tmp");
    path.with_file_name(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "aura-config-test-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn creates_default_file_when_missing() {
        let dir = temp_dir("missing");
        let path = dir.join("config.toml");
        let loaded = load(&path).unwrap();
        assert_eq!(loaded.status, LoadStatus::Created);
        assert_eq!(loaded.config.config_version, CURRENT_CONFIG_VERSION);
        assert_eq!(loaded.config.log_level, LogLevel::Info);
        assert_eq!(loaded.config.mode_preference, ModePreference::Auto);
        assert_eq!(loaded.config.switch_debounce_ms, 1500);
        assert!(path.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn loads_existing_current_file() {
        let dir = temp_dir("existing");
        let path = dir.join("config.toml");
        fs::write(
            &path,
            "config_version = 2\nlog_level = \"debug\"\nmode_preference = \"tablet\"\nswitch_debounce_ms = 2000\n",
        )
        .unwrap();
        let loaded = load(&path).unwrap();
        assert_eq!(loaded.status, LoadStatus::Loaded);
        assert_eq!(loaded.config.log_level, LogLevel::Debug);
        assert_eq!(loaded.config.mode_preference, ModePreference::Tablet);
        assert_eq!(loaded.config.switch_debounce_ms, 2000);
        // Missing `exit_on_escape` takes the default.
        assert!(loaded.config.exit_on_escape);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn migrates_version_0_and_keeps_backup() {
        let dir = temp_dir("migrate");
        let path = dir.join("config.toml");
        let legacy = "log_level = \"warn\"\nswitch_debounce_ms = 900\n";
        fs::write(&path, legacy).unwrap();

        let loaded = load(&path).unwrap();
        assert_eq!(loaded.status, LoadStatus::Migrated { from: 0 });
        assert_eq!(loaded.config.config_version, CURRENT_CONFIG_VERSION);
        assert_eq!(loaded.config.log_level, LogLevel::Warn);
        assert_eq!(loaded.config.switch_debounce_ms, 900);
        assert_eq!(loaded.config.mode_preference, ModePreference::Auto);

        let backup = dir.join("config.toml.bak-v0");
        assert_eq!(fs::read_to_string(&backup).unwrap(), legacy);

        let new_text = fs::read_to_string(&path).unwrap();
        assert!(new_text.contains("config_version = 2"));

        // Second load must not migrate again.
        let again = load(&path).unwrap();
        assert_eq!(again.status, LoadStatus::Loaded);
        assert_eq!(again.config, loaded.config);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn migrates_version_1_to_2_with_defaults() {
        let dir = temp_dir("migrate-v1");
        let path = dir.join("config.toml");
        let legacy = "config_version = 1\nlog_level = \"debug\"\n";
        fs::write(&path, legacy).unwrap();

        let loaded = load(&path).unwrap();
        assert_eq!(loaded.status, LoadStatus::Migrated { from: 1 });
        assert_eq!(loaded.config.config_version, CURRENT_CONFIG_VERSION);
        assert_eq!(loaded.config.log_level, LogLevel::Debug);
        assert_eq!(loaded.config.theme, ThemePreference::Auto);
        assert_eq!(loaded.config.performance_profile, PerformancePreference::Auto);
        assert!(!loaded.config.reduced_transparency);

        let backup = dir.join("config.toml.bak-v1");
        assert_eq!(fs::read_to_string(&backup).unwrap(), legacy);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_newer_version_and_keeps_file() {
        let dir = temp_dir("newer");
        let path = dir.join("config.toml");
        let future = "config_version = 99\nlog_level = \"info\"\n";
        fs::write(&path, future).unwrap();
        let err = load(&path).unwrap_err();
        assert!(matches!(
            err,
            ConfigError::NewerVersion {
                found: 99,
                supported: 2
            }
        ));
        assert_eq!(fs::read_to_string(&path).unwrap(), future);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_out_of_range_debounce() {
        let dir = temp_dir("debounce");
        let path = dir.join("config.toml");
        fs::write(&path, "config_version = 2\nswitch_debounce_ms = 50\n").unwrap();
        let err = load(&path).unwrap_err();
        assert!(matches!(
            err,
            ConfigError::Invalid {
                field: "switch_debounce_ms",
                ..
            }
        ));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_malformed_toml() {
        let dir = temp_dir("malformed");
        let path = dir.join("config.toml");
        fs::write(&path, "config_version = [not valid\n").unwrap();
        let err = load(&path).unwrap_err();
        assert!(matches!(err, ConfigError::Parse { .. }));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_bad_version_type() {
        let dir = temp_dir("badversion");
        let path = dir.join("config.toml");
        fs::write(&path, "config_version = \"one\"\n").unwrap();
        let err = load(&path).unwrap_err();
        assert!(matches!(err, ConfigError::BadVersionValue));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_roundtrip() {
        let dir = temp_dir("roundtrip");
        let path = dir.join("nested").join("config.toml");
        let mut config = Config::default();
        config.log_level = LogLevel::Trace;
        config.exit_on_escape = false;
        save(&path, &config).unwrap();
        let loaded = load(&path).unwrap();
        assert_eq!(loaded.status, LoadStatus::Loaded);
        assert_eq!(loaded.config, config);
        let _ = fs::remove_dir_all(&dir);
    }
}
