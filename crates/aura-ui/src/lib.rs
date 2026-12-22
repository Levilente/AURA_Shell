//! AURA visual engine and design system (M2).
//!
//! - `theme`: design tokens, light/dark themes, the AURA Glass material set,
//!   and WCAG contrast checks (accessibility foundation).
//! - `profile`: High / Balanced / BatterySaver effect budgets.
//! - `animation`: easing curves and interruptible tweens.
//! - `renderer`: wgpu renderer for a real Win32 window (procedural wallpaper,
//!   frosted glass panel with backdrop blur and shadow, soft-acrylic dock).

pub mod animation;
pub mod profile;
pub mod renderer;
pub mod theme;
