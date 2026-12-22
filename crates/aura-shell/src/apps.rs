//! App listing for the M3 Home grid and App Drawer.
//!
//! Reads the Start Menu (per-user and all-users Programs folders) and returns
//! shortcut names. Launch, icons and UWP/MSIX discovery belong to M5.

use std::collections::BTreeSet;
use std::path::Path;

use aura_ui::home::AppEntry;

/// Discover installed app names from Start Menu shortcuts. Sorted, unique.
pub fn discover() -> Vec<AppEntry> {
    let mut names: BTreeSet<String> = BTreeSet::new();
    for dir in start_menu_dirs() {
        collect_shortcuts(Path::new(&dir), &mut names);
    }
    names.into_iter().map(|name| AppEntry { name }).collect()
}

fn start_menu_dirs() -> Vec<String> {
    let mut dirs = Vec::new();
    if let Some(program_data) = std::env::var_os("ProgramData") {
        dirs.push(
            Path::new(&program_data)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs")
                .to_string_lossy()
                .into_owned(),
        );
    }
    if let Some(app_data) = std::env::var_os("APPDATA") {
        dirs.push(
            Path::new(&app_data)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs")
                .to_string_lossy()
                .into_owned(),
        );
    }
    dirs
}

fn collect_shortcuts(dir: &Path, names: &mut BTreeSet<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_shortcuts(&path, names);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("lnk"))
            .unwrap_or(false)
        {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                let clean = stem.trim();
                if !clean.is_empty() && !is_noise(clean) {
                    names.insert(clean.to_string());
                }
            }
        }
    }
}

/// Filter helper and uninstall shortcuts that clutter the grid.
fn is_noise(name: &str) -> bool {
    let lower = name.to_lowercase();
    const NOISE: [&str; 8] = [
        "uninstall",
        "readme",
        "help",
        "documentation",
        "website",
        "release notes",
        "manual",
        "remove",
    ];
    NOISE.iter().any(|word| lower.contains(word))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_filter_matches_expected() {
        assert!(is_noise("Uninstall Chrome"));
        assert!(is_noise("Readme"));
        assert!(is_noise("Help"));
        assert!(!is_noise("Google Chrome"));
        assert!(!is_noise("File Explorer"));
    }

    #[test]
    fn discover_returns_sorted_unique_names() {
        let apps = discover();
        assert!(apps.iter().all(|a| !a.name.is_empty()));
        let mut sorted = apps.clone();
        sorted.sort_by(|a, b| a.name.cmp(&b.name));
        assert_eq!(apps, sorted);
    }
}
