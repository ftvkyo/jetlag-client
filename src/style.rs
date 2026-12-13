use clay_layout::{Color, text::TextConfig};

#[derive(Default)]
pub struct Style {}

impl Style {
    pub fn default_text(&self) -> TextConfig {
        TextConfig {
            color: Color::u_rgb(255, 255, 255),
            font_id: 1,
            font_size: 18,
            ..Default::default()
        }
    }

    pub fn error_text(&self) -> TextConfig {
        TextConfig {
            color: Color::u_rgb(0xf3, 0x8b, 0xa8),
            font_id: 1,
            font_size: 18,
            ..Default::default()
        }
    }
}
