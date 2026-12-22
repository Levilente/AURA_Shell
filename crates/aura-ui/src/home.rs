//! AURA Home screen layout (M3): clock, app grid, dock, app drawer and search.
//!
//! All coordinates are logical pixels. The renderer scales them by the DPI
//! factor. The app list comes from real Start Menu shortcuts (aura-shell).

use crate::theme::{Rgba, Theme};
use crate::ui::Frame;

#[derive(Debug, Clone, PartialEq)]
pub struct AppEntry {
    pub name: String,
}

const TILE_COLORS: [Rgba; 8] = [
    Rgba::rgb(76, 141, 255),
    Rgba::rgb(146, 110, 255),
    Rgba::rgb(46, 184, 168),
    Rgba::rgb(240, 150, 60),
    Rgba::rgb(232, 104, 140),
    Rgba::rgb(86, 190, 110),
    Rgba::rgb(92, 104, 230),
    Rgba::rgb(56, 168, 232),
];

pub const TILE_TEXT: Rgba = Rgba::rgb(255, 255, 255);

/// Stable tile color from the app name (FNV-1a hash).
pub fn tile_color(name: &str) -> Rgba {
    let mut hash: u32 = 2166136261;
    for b in name.bytes() {
        hash ^= b as u32;
        hash = hash.wrapping_mul(16777619);
    }
    TILE_COLORS[(hash as usize) % TILE_COLORS.len()]
}

/// First letter or digit of the app name, uppercase.
pub fn monogram(name: &str) -> String {
    name.chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_string())
}

/// Case-insensitive substring filter. Returns indices into `apps`.
pub fn filter_apps(apps: &[AppEntry], query: &str) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    apps.iter()
        .enumerate()
        .filter(|(_, app)| q.is_empty() || app.name.to_lowercase().contains(&q))
        .map(|(i, _)| i)
        .collect()
}

fn short_name(name: &str) -> String {
    if name.chars().count() <= 14 {
        name.to_string()
    } else {
        let mut short: String = name.chars().take(12).collect();
        short.push_str("..");
        short
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitKind {
    App(usize),
    ToggleDrawer,
    SearchBox,
    DrawerPanel,
    Page(usize),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitArea {
    pub kind: HitKind,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl HitArea {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x <= self.x + self.w && y >= self.y && y <= self.y + self.h
    }
}

pub struct HomeState<'a> {
    pub theme: &'a Theme,
    pub apps: &'a [AppEntry],
    pub drawer_open: bool,
    pub query: &'a str,
    /// Current page index, shared by the Home grid and the App Drawer grid.
    pub page: usize,
    pub clock: &'a str,
    pub date: &'a str,
    pub battery: &'a str,
}

fn app_tile(
    frame: &mut Frame,
    hits: &mut Vec<HitArea>,
    theme: &Theme,
    app: &AppEntry,
    index: usize,
    x: f32,
    y: f32,
    tile: f32,
    font_px: f32,
) {
    let color = tile_color(&app.name);
    frame.rounded_rect(x, y, tile, tile, tile * 0.24, color);
    let glyph_top = y + (tile - font_px * 1.20) * 0.5;
    frame.text_centered(x + tile * 0.5, glyph_top, font_px, TILE_TEXT, monogram(&app.name));
    frame.text_centered(
        x + tile * 0.5,
        y + tile + 8.0,
        13.0,
        theme.text_secondary,
        short_name(&app.name),
    );
    hits.push(HitArea {
        kind: HitKind::App(index),
        x: x - 8.0,
        y: y - 8.0,
        w: tile + 16.0,
        h: tile + 34.0,
    });
}

fn page_dots(
    frame: &mut Frame,
    hits: &mut Vec<HitArea>,
    theme: &Theme,
    center_x: f32,
    y: f32,
    pages: usize,
    active: usize,
) {
    let dot_spacing = 18.0;
    let dots_w = (pages - 1) as f32 * dot_spacing;
    for page in 0..pages {
        let cx = center_x - dots_w * 0.5 + page as f32 * dot_spacing;
        let color = if page == active {
            theme.accent
        } else {
            Rgba::rgba(theme.text_secondary.r, theme.text_secondary.g, theme.text_secondary.b, 110)
        };
        frame.rounded_rect(cx - 4.0, y - 4.0, 8.0, 8.0, 4.0, color);
        hits.push(HitArea {
            kind: HitKind::Page(page),
            x: cx - 14.0,
            y: y - 16.0,
            w: 28.0,
            h: 32.0,
        });
    }
}

/// Build one Home frame (or the App Drawer when `drawer_open`) and return hit areas.
pub fn build(frame: &mut Frame, state: &HomeState, width: f32, height: f32) -> Vec<HitArea> {
    let theme = state.theme;
    let mut hits: Vec<HitArea> = Vec::new();

    // Clock and date.
    frame.text(48.0, 28.0, 34.0, theme.text_primary, state.clock);
    frame.text(48.0, 76.0, 15.0, theme.text_secondary, state.date);

    // Battery pill.
    let battery_w = 150.0;
    let bx = width - 48.0 - battery_w;
    frame.rounded_rect(
        bx,
        26.0,
        battery_w,
        38.0,
        19.0,
        Rgba::rgba(theme.surface.r, theme.surface.g, theme.surface.b, 220),
    );
    frame.text(
        bx + 18.0,
        37.0,
        14.0,
        theme.text_primary,
        format!("Battery {}", state.battery),
    );

    // App drawer toggle.
    let toggle_w = 124.0;
    let toggle_x = width - 48.0 - toggle_w;
    let toggle_y = 76.0;
    frame.rounded_rect(
        toggle_x,
        toggle_y,
        toggle_w,
        36.0,
        18.0,
        Rgba::rgba(theme.surface.r, theme.surface.g, theme.surface.b, 220),
    );
    frame.text_centered(
        toggle_x + toggle_w * 0.5,
        toggle_y + 9.0,
        14.0,
        theme.text_primary,
        if state.drawer_open { "Close apps" } else { "All apps" },
    );
    hits.push(HitArea {
        kind: HitKind::ToggleDrawer,
        x: toggle_x,
        y: toggle_y,
        w: toggle_w,
        h: 36.0,
    });

    if state.drawer_open {
        build_drawer(frame, state, width, height, &mut hits);
        return hits;
    }

    // Home grid.
    let landscape = width >= height;
    let cols: usize = if landscape { 4 } else { 3 };
    let cell_w = 128.0;
    let cell_h = 132.0;
    let grid_top = 152.0;
    let dock_zone = 160.0;
    let rows = (((height - grid_top - dock_zone) / cell_h).floor() as usize).max(1);
    let per_page = (cols * rows).max(1);
    let pages = ((state.apps.len() + per_page - 1) / per_page).max(1);
    let page = state.page.min(pages - 1);
    let start_x = (width - cols as f32 * cell_w) * 0.5;

    let first = page * per_page;
    for (slot, app) in state.apps.iter().skip(first).take(per_page).enumerate() {
        let row = slot / cols;
        let col = slot % cols;
        let tx = start_x + col as f32 * cell_w + (cell_w - 92.0) * 0.5;
        let ty = grid_top + row as f32 * cell_h;
        app_tile(frame, &mut hits, theme, app, first + slot, tx, ty, 92.0, 40.0);
    }
    if state.apps.is_empty() {
        frame.text(
            48.0,
            grid_top,
            16.0,
            theme.text_secondary,
            "No apps found in the Start Menu.",
        );
    }

    // Page dots (tap a dot to jump to that page).
    page_dots(frame, &mut hits, theme, width * 0.5, height - 134.0, pages, page);

    // Dock tiles inside the soft-acrylic dock drawn by the glass renderer.
    // Dock rect (logical): 440 x 72, center y = height - 72.
    let dock_top = height - 108.0;
    let dock_count = state.apps.len().min(4);
    let tile = 46.0;
    let gap = (440.0 - dock_count.max(1) as f32 * tile) / (dock_count.max(1) as f32 + 1.0);
    for (i, app) in state.apps.iter().take(dock_count).enumerate() {
        let x = width * 0.5 - 220.0 + gap + i as f32 * (tile + gap);
        let y = dock_top + (72.0 - tile) * 0.5;
        frame.rounded_rect(x, y, tile, tile, 13.0, tile_color(&app.name));
        frame.text_centered(
            x + tile * 0.5,
            y + (tile - 22.0 * 1.2) * 0.5,
            22.0,
            TILE_TEXT,
            monogram(&app.name),
        );
        hits.push(HitArea {
            kind: HitKind::App(i),
            x,
            y,
            w: tile,
            h: tile,
        });
    }

    frame.text(
        48.0,
        height - 42.0,
        12.0,
        theme.text_secondary,
        "Tab: apps  |  Esc: close",
    );

    hits
}

fn build_drawer(frame: &mut Frame, state: &HomeState, width: f32, height: f32, hits: &mut Vec<HitArea>) {
    let theme = state.theme;
    let panel_x = 40.0;
    let panel_y = 128.0;
    let panel_w = width - 80.0;
    let panel_h = (height - panel_y - 132.0).max(220.0);
    frame.rounded_rect(
        panel_x,
        panel_y,
        panel_w,
        panel_h,
        28.0,
        Rgba::rgba(theme.surface.r, theme.surface.g, theme.surface.b, 238),
    );
    hits.push(HitArea {
        kind: HitKind::DrawerPanel,
        x: panel_x,
        y: panel_y,
        w: panel_w,
        h: panel_h,
    });

    // Search box.
    let sx = panel_x + 28.0;
    let sy = panel_y + 24.0;
    let sw = panel_w - 56.0;
    frame.rounded_rect(
        sx,
        sy,
        sw,
        50.0,
        16.0,
        Rgba::rgba(theme.text_primary.r, theme.text_primary.g, theme.text_primary.b, 26),
    );
    hits.push(HitArea {
        kind: HitKind::SearchBox,
        x: sx,
        y: sy,
        w: sw,
        h: 50.0,
    });
    if state.query.is_empty() {
        frame.text(sx + 18.0, sy + 16.0, 16.0, theme.text_secondary, "Search apps");
    } else {
        frame.text(
            sx + 18.0,
            sy + 16.0,
            16.0,
            theme.text_primary,
            format!("{}_", state.query),
        );
    }

    // Filtered app grid.
    let matches = filter_apps(state.apps, state.query);
    let landscape = width >= height;
    let cols: usize = if landscape { 5 } else { 4 };
    let cell_w = 128.0;
    let cell_h = 116.0;
    let grid_top = sy + 72.0;
    let grid_left = panel_x + 28.0;
    let rows_cap = (((panel_y + panel_h - 56.0 - grid_top) / cell_h).floor() as usize).max(1);
    let per_page = (cols * rows_cap).max(1);
    let pages = ((matches.len() + per_page - 1) / per_page).max(1);
    let page = state.page.min(pages - 1);
    let first = page * per_page;

    for (slot, &app_index) in matches.iter().skip(first).take(per_page).enumerate() {
        let Some(app) = state.apps.get(app_index) else {
            continue;
        };
        let row = slot / cols;
        let col = slot % cols;
        let x = grid_left + col as f32 * cell_w + (cell_w - 64.0) * 0.5;
        let y = grid_top + row as f32 * cell_h;
        app_tile(frame, hits, theme, app, app_index, x, y, 64.0, 28.0);
    }
    if pages > 1 {
        page_dots(frame, hits, theme, panel_x + panel_w * 0.5, panel_y + panel_h - 24.0, pages, page);
    }
    if matches.is_empty() && !state.apps.is_empty() {
        frame.text(panel_x + 32.0, grid_top + 8.0, 16.0, theme.text_secondary, "No apps match.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apps() -> Vec<AppEntry> {
        ["File Explorer", "Microsoft Edge", "Settings", "Notepad", "Xbox"]
            .iter()
            .map(|name| AppEntry { name: name.to_string() })
            .collect()
    }

    #[test]
    fn monogram_uses_first_alphanumeric() {
        assert_eq!(monogram("7-Zip"), "7");
        assert_eq!(monogram("  microsoft Edge"), "M");
        assert_eq!(monogram("!!!"), "?");
    }

    #[test]
    fn tile_color_is_stable_and_in_palette() {
        assert_eq!(tile_color("Notepad"), tile_color("Notepad"));
        assert!(TILE_COLORS.contains(&tile_color("Notepad")));
        assert!(TILE_COLORS.contains(&tile_color("Microsoft Edge")));
    }

    #[test]
    fn filter_is_case_insensitive_substring() {
        let list = apps();
        assert_eq!(filter_apps(&list, "").len(), 5);
        assert_eq!(filter_apps(&list, "EDGE"), vec![1]);
        assert_eq!(filter_apps(&list, "  set  "), vec![2]);
        assert!(filter_apps(&list, "zzz").is_empty());
    }

    #[test]
    fn home_builds_tiles_and_hits() {
        let theme = Theme::dark();
        let list = apps();
        let state = HomeState {
            theme: &theme,
            apps: &list,
            drawer_open: false,
            query: "",
            page: 0,
            clock: "14:05",
            date: "Monday, 22 December",
            battery: "82%",
        };
        let mut frame = Frame::default();
        let hits = build(&mut frame, &state, 1368.0, 912.0);
        assert!(frame.shapes.len() >= 5);
        assert!(frame.texts.iter().any(|t| t.text == "14:05"));
        let app_hits = hits.iter().filter(|h| matches!(h.kind, HitKind::App(_))).count();
        assert!(app_hits >= 5);
        assert!(hits.iter().any(|h| h.kind == HitKind::ToggleDrawer));
    }

    #[test]
    fn drawer_filters_apps_and_adds_panel() {
        let theme = Theme::dark();
        let list = apps();
        let state = HomeState {
            theme: &theme,
            apps: &list,
            drawer_open: true,
            query: "note",
            page: 0,
            clock: "14:05",
            date: "Monday, 22 December",
            battery: "82%",
        };
        let mut frame = Frame::default();
        let hits = build(&mut frame, &state, 1368.0, 912.0);
        assert!(hits.iter().any(|h| h.kind == HitKind::DrawerPanel));
        assert!(hits.iter().any(|h| h.kind == HitKind::SearchBox));
        let app_hits: Vec<_> = hits
            .iter()
            .filter_map(|h| match h.kind {
                HitKind::App(i) => Some(i),
                _ => None,
            })
            .collect();
        assert_eq!(app_hits, vec![3]); // only Notepad
        assert!(frame.texts.iter().any(|t| t.text.contains("note")));
    }

    #[test]
    fn pages_show_different_tiles_and_dots_are_tappable() {
        let theme = Theme::dark();
        let list: Vec<AppEntry> = (0..40)
            .map(|i| AppEntry { name: format!("App {i:02}") })
            .collect();
        let state = HomeState {
            theme: &theme,
            apps: &list,
            drawer_open: false,
            query: "",
            page: 0,
            clock: "14:05",
            date: "Monday, 22 December",
            battery: "82%",
        };
        let app_indices = |hits: &[HitArea]| -> Vec<usize> {
            hits.iter()
                .filter_map(|h| match h.kind {
                    HitKind::App(i) => Some(i),
                    _ => None,
                })
                .collect()
        };
        let mut frame = Frame::default();
        let hits = build(&mut frame, &state, 1368.0, 912.0);
        assert!(hits.iter().any(|h| h.kind == HitKind::Page(1)));
        let page0 = app_indices(&hits);
        assert!(page0.contains(&0));
        assert!(!page0.contains(&16)); // landscape: 4 cols x 4 rows = 16 per page
        assert!(!hits.iter().any(|h| matches!(h.kind, HitKind::Page(3)))); // 40 apps = 3 pages

        let state1 = HomeState { page: 1, ..state };
        let mut frame1 = Frame::default();
        let hits1 = build(&mut frame1, &state1, 1368.0, 912.0);
        assert!(app_indices(&hits1).contains(&16));

        // Drawer grid pages too when the list is long.
        let state2 = HomeState { drawer_open: true, ..state };
        let mut frame2 = Frame::default();
        let hits2 = build(&mut frame2, &state2, 1368.0, 912.0);
        assert!(hits2.iter().any(|h| h.kind == HitKind::Page(1)));
    }
}
