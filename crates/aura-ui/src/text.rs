//! Font loading and glyph rasterization for the AURA UI (fontdue).

pub const ATLAS_SIZE: u32 = 1024;

pub struct FontFace {
    font: fontdue::Font,
}

pub struct RasterGlyph {
    pub xmin: i32,
    pub ymin: i32,
    pub width: u32,
    pub height: u32,
    pub advance: f32,
    pub coverage: Vec<u8>,
}

impl FontFace {
    /// Load Segoe UI (or Arial) from the Windows fonts folder.
    pub fn load_system() -> Option<Self> {
        for path in [
            "C:/Windows/Fonts/segoeui.ttf",
            "C:/Windows/Fonts/arial.ttf",
        ] {
            if let Ok(bytes) = std::fs::read(path) {
                if let Ok(font) = fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default())
                {
                    return Some(Self { font });
                }
            }
        }
        None
    }

    pub fn rasterize(&self, ch: char, px: f32) -> RasterGlyph {
        let (metrics, coverage) = self.font.rasterize(ch, px);
        RasterGlyph {
            xmin: metrics.xmin,
            ymin: metrics.ymin,
            width: metrics.width as u32,
            height: metrics.height as u32,
            advance: metrics.advance_width,
            coverage,
        }
    }

    pub fn advance(&self, ch: char, px: f32) -> f32 {
        self.font.metrics(ch, px).advance_width
    }

    pub fn measure(&self, text: &str, px: f32) -> f32 {
        text.chars().map(|ch| self.advance(ch, px)).sum()
    }

    /// Distance from the top of the line box to the baseline.
    pub fn ascent(&self, px: f32) -> f32 {
        self.font
            .horizontal_line_metrics(px)
            .map(|m| m.ascent)
            .unwrap_or(px * 0.8)
    }
}
