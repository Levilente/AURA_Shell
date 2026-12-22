//! AURA visual engine and design system (M2/M3).
//!
//! - `theme`: design tokens, light/dark themes, the AURA Glass material set,
//!   and WCAG contrast checks (accessibility foundation).
//! - `profile`: High / Balanced / BatterySaver effect budgets.
//! - `animation`: easing curves and interruptible tweens.
//! - `renderer`: wgpu renderer for a real Win32 window (procedural wallpaper,
//!   frosted glass panel with backdrop blur and shadow, soft-acrylic dock),
//!   plus the UI overlay pipeline (rounded shapes and text).
//! - `ui`: draw-list types (shapes and text in logical pixels).
//! - `text`: Segoe UI loading and glyph rasterization (fontdue).
//! - `home`: AURA Home screen layout: clock, app grid, dock, app drawer, search.

pub mod animation;
pub mod home;
pub mod profile;
pub mod renderer;
pub mod text;
pub mod theme;
pub mod ui;
