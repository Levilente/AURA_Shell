//! Design tokens and the AURA Glass material system.
//!
//! Colors are sRGB bytes. Contrast checks use the WCAG 2.x formula, used as
//! the accessibility foundation until the full UI has real controls.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// sRGB components in 0.0..=1.0.
    pub fn to_f32(self) -> [f32; 3] {
        [
            self.r as f32 / 255.0,
            self.g as f32 / 255.0,
            self.b as f32 / 255.0,
        ]
    }

    /// WCAG 2.x relative luminance of an sRGB color.
    pub fn relative_luminance(self) -> f32 {
        fn channel(value: u8) -> f32 {
            let s = value as f32 / 255.0;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * channel(self.r) + 0.7152 * channel(self.g) + 0.0722 * channel(self.b)
    }
}

/// WCAG contrast ratio between two opaque colors: 1.0 (same) to 21.0 (black/white).
pub fn contrast_ratio(a: Rgba, b: Rgba) -> f32 {
    let la = a.relative_luminance();
    let lb = b.relative_luminance();
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

impl ThemeMode {
    pub fn as_str(self) -> &'static str {
        match self {
            ThemeMode::Dark => "dark",
            ThemeMode::Light => "light",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MaterialKind {
    UltraGlass,
    FrostedGlass,
    DarkGlass,
    SoftAcrylic,
    ClearGlass,
    SolidSurface,
}

impl MaterialKind {
    pub const ALL: [MaterialKind; 6] = [
        MaterialKind::UltraGlass,
        MaterialKind::FrostedGlass,
        MaterialKind::DarkGlass,
        MaterialKind::SoftAcrylic,
        MaterialKind::ClearGlass,
        MaterialKind::SolidSurface,
    ];

    pub fn name(self) -> &'static str {
        match self {
            MaterialKind::UltraGlass => "Ultra Glass",
            MaterialKind::FrostedGlass => "Frosted Glass",
            MaterialKind::DarkGlass => "Dark Glass",
            MaterialKind::SoftAcrylic => "Soft Acrylic",
            MaterialKind::ClearGlass => "Clear Glass",
            MaterialKind::SolidSurface => "Solid Surface",
        }
    }
}

/// One glass material. `blur_radius` is in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialSpec {
    pub kind: MaterialKind,
    pub tint: Rgba,
    pub tint_strength: f32,
    pub blur_radius: f32,
    pub border_strength: f32,
    pub shadow_strength: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub mode: ThemeMode,
    pub wallpaper_base: Rgba,
    pub wallpaper_accent: Rgba,
    pub surface: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub accent: Rgba,
    pub materials: [MaterialSpec; 6],
    /// Corner radius steps in logical pixels.
    pub radius_sm: f32,
    pub radius_md: f32,
    pub radius_lg: f32,
    /// Base spacing unit in logical pixels (spacing scale: 1x, 2x, 3x, 4x).
    pub spacing_unit: f32,
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            mode: ThemeMode::Dark,
            wallpaper_base: Rgba::rgb(11, 15, 23),
            wallpaper_accent: Rgba::rgb(61, 123, 255),
            surface: Rgba::rgb(17, 21, 31),
            text_primary: Rgba::rgb(232, 237, 244),
            text_secondary: Rgba::rgb(176, 187, 203),
            accent: Rgba::rgb(112, 164, 255),
            materials: [
                MaterialSpec {
                    kind: MaterialKind::UltraGlass,
                    tint: Rgba::rgb(245, 248, 255),
                    tint_strength: 0.16,
                    blur_radius: 28.0,
                    border_strength: 0.9,
                    shadow_strength: 0.35,
                },
                MaterialSpec {
                    kind: MaterialKind::FrostedGlass,
                    tint: Rgba::rgb(235, 240, 250),
                    tint_strength: 0.20,
                    blur_radius: 18.0,
                    border_strength: 0.8,
                    shadow_strength: 0.45,
                },
                MaterialSpec {
                    kind: MaterialKind::DarkGlass,
                    tint: Rgba::rgb(16, 20, 28),
                    tint_strength: 0.58,
                    blur_radius: 20.0,
                    border_strength: 0.5,
                    shadow_strength: 0.40,
                },
                MaterialSpec {
                    kind: MaterialKind::SoftAcrylic,
                    tint: Rgba::rgb(24, 28, 38),
                    tint_strength: 0.55,
                    blur_radius: 14.0,
                    border_strength: 0.45,
                    shadow_strength: 0.35,
                },
                MaterialSpec {
                    kind: MaterialKind::ClearGlass,
                    tint: Rgba::rgb(240, 244, 252),
                    tint_strength: 0.10,
                    blur_radius: 10.0,
                    border_strength: 0.7,
                    shadow_strength: 0.25,
                },
                MaterialSpec {
                    kind: MaterialKind::SolidSurface,
                    tint: Rgba::rgb(18, 22, 31),
                    tint_strength: 1.0,
                    blur_radius: 0.0,
                    border_strength: 0.0,
                    shadow_strength: 0.20,
                },
            ],
            radius_sm: 8.0,
            radius_md: 14.0,
            radius_lg: 22.0,
            spacing_unit: 4.0,
        }
    }

    pub fn light() -> Self {
        Self {
            mode: ThemeMode::Light,
            wallpaper_base: Rgba::rgb(233, 238, 246),
            wallpaper_accent: Rgba::rgb(108, 156, 255),
            surface: Rgba::rgb(247, 249, 252),
            text_primary: Rgba::rgb(16, 21, 31),
            text_secondary: Rgba::rgb(69, 80, 97),
            accent: Rgba::rgb(32, 96, 200),
            materials: [
                MaterialSpec {
                    kind: MaterialKind::UltraGlass,
                    tint: Rgba::rgb(255, 255, 255),
                    tint_strength: 0.35,
                    blur_radius: 24.0,
                    border_strength: 0.7,
                    shadow_strength: 0.25,
                },
                MaterialSpec {
                    kind: MaterialKind::FrostedGlass,
                    tint: Rgba::rgb(255, 255, 255),
                    tint_strength: 0.45,
                    blur_radius: 18.0,
                    border_strength: 0.6,
                    shadow_strength: 0.30,
                },
                MaterialSpec {
                    kind: MaterialKind::DarkGlass,
                    tint: Rgba::rgb(24, 28, 36),
                    tint_strength: 0.70,
                    blur_radius: 20.0,
                    border_strength: 0.4,
                    shadow_strength: 0.30,
                },
                MaterialSpec {
                    kind: MaterialKind::SoftAcrylic,
                    tint: Rgba::rgb(250, 252, 255),
                    tint_strength: 0.65,
                    blur_radius: 14.0,
                    border_strength: 0.5,
                    shadow_strength: 0.25,
                },
                MaterialSpec {
                    kind: MaterialKind::ClearGlass,
                    tint: Rgba::rgb(255, 255, 255),
                    tint_strength: 0.20,
                    blur_radius: 10.0,
                    border_strength: 0.6,
                    shadow_strength: 0.20,
                },
                MaterialSpec {
                    kind: MaterialKind::SolidSurface,
                    tint: Rgba::rgb(247, 249, 252),
                    tint_strength: 1.0,
                    blur_radius: 0.0,
                    border_strength: 0.0,
                    shadow_strength: 0.15,
                },
            ],
            radius_sm: 8.0,
            radius_md: 14.0,
            radius_lg: 22.0,
            spacing_unit: 4.0,
        }
    }

    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::dark(),
            ThemeMode::Light => Self::light(),
        }
    }

    pub fn material(&self, kind: MaterialKind) -> &MaterialSpec {
        self.materials
            .iter()
            .find(|m| m.kind == kind)
            .expect("all material kinds are present in the theme")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_material_kinds_are_present() {
        for theme in [Theme::dark(), Theme::light()] {
            for kind in MaterialKind::ALL {
                let spec = theme.material(kind);
                assert_eq!(spec.kind, kind);
                assert!((0.0..=1.0).contains(&spec.tint_strength));
                assert!(spec.blur_radius >= 0.0);
            }
        }
    }

    #[test]
    fn solid_surface_has_no_blur() {
        for theme in [Theme::dark(), Theme::light()] {
            let solid = theme.material(MaterialKind::SolidSurface);
            assert_eq!(solid.blur_radius, 0.0);
            assert_eq!(solid.tint_strength, 1.0);
        }
    }

    #[test]
    fn text_contrast_meets_wcag() {
        for theme in [Theme::dark(), Theme::light()] {
            let primary_on_surface = contrast_ratio(theme.text_primary, theme.surface);
            assert!(
                primary_on_surface >= 7.0,
                "{:?}: primary text contrast {primary_on_surface:.2} < 7.0",
                theme.mode
            );
            let secondary_on_surface = contrast_ratio(theme.text_secondary, theme.surface);
            assert!(
                secondary_on_surface >= 4.5,
                "{:?}: secondary text contrast {secondary_on_surface:.2} < 4.5",
                theme.mode
            );
            let primary_on_wallpaper = contrast_ratio(theme.text_primary, theme.wallpaper_base);
            assert!(
                primary_on_wallpaper >= 4.5,
                "{:?}: text on wallpaper contrast {primary_on_wallpaper:.2} < 4.5",
                theme.mode
            );
        }
    }

    #[test]
    fn accent_is_visible_on_surface() {
        for theme in [Theme::dark(), Theme::light()] {
            let ratio = contrast_ratio(theme.accent, theme.surface);
            assert!(
                ratio >= 3.0,
                "{:?}: accent contrast {ratio:.2} < 3.0",
                theme.mode
            );
        }
    }

    #[test]
    fn contrast_formula_endpoints() {
        assert!((contrast_ratio(Rgba::rgb(0, 0, 0), Rgba::rgb(255, 255, 255)) - 21.0).abs() < 0.01);
        assert!((contrast_ratio(Rgba::rgb(120, 130, 140), Rgba::rgb(120, 130, 140)) - 1.0).abs() < 0.001);
    }
}
