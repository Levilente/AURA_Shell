//! UI draw list: rounded shapes and text in logical pixels.

use crate::theme::Rgba;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub radius: f32,
    pub color: Rgba,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextItem {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub color: Rgba,
    pub text: String,
    pub align: TextAlign,
}

/// One frame of UI content. Coordinates are logical pixels.
#[derive(Debug, Default, Clone)]
pub struct Frame {
    pub shapes: Vec<Shape>,
    pub texts: Vec<TextItem>,
}

impl Frame {
    pub fn rounded_rect(&mut self, x: f32, y: f32, w: f32, h: f32, radius: f32, color: Rgba) {
        self.shapes.push(Shape {
            x,
            y,
            w,
            h,
            radius,
            color,
        });
    }

    pub fn text(&mut self, x: f32, y: f32, size: f32, color: Rgba, text: impl Into<String>) {
        self.texts.push(TextItem {
            x,
            y,
            size,
            color,
            text: text.into(),
            align: TextAlign::Left,
        });
    }

    pub fn text_centered(&mut self, x: f32, y: f32, size: f32, color: Rgba, text: impl Into<String>) {
        self.texts.push(TextItem {
            x,
            y,
            size,
            color,
            text: text.into(),
            align: TextAlign::Center,
        });
    }
}
