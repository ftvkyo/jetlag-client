use clay_layout::{Color, grow, layout::{Alignment, Padding}, text::TextConfig};

use crate::{app::PointerData, custom_clay_elements::{ClayScope, Dec}};


pub struct ButtonConfig {
    padding: u16,
    border_width: u16,
    border_radius: f32,
    border_color: Color,
    background_color: Color,
    hovered_background_color: Color,
    hovered_text_color: Color
}

impl Default for ButtonConfig{
    fn default() -> Self {
        Self { 
            padding: 4,
            border_width: 2,
            border_radius: 4.0,
            border_color: Color::u_rgb(255, 255, 255),
            background_color: Color::u_rgba(0, 0, 0, 0),
            hovered_background_color: Color::u_rgb(255, 255, 255),
            hovered_text_color: Color::u_rgb(0, 0, 0),
        }
    }
}

pub fn render_button<'a>(clay: &mut ClayScope<'a>, text: &str, cfg: &ButtonConfig, text_config: &TextConfig, pointer_state: &'a PointerData) -> bool {
    
    let mut hovered = false;
    
    clay.with(Dec::new()
        .layout()
            .width(grow!())
        .end(), |c| {

            c.with(Dec::new()
                .border()
                    .all_directions(cfg.border_width)
                    .color(cfg.border_color)
                .end()
                .background_color(if c.hovered() {cfg.hovered_background_color} else {cfg.background_color})
                .corner_radius()
                    .all(cfg.border_radius)
                .end()
                .layout()
                    .child_alignment(Alignment::center())
                    .padding(Padding::all(cfg.padding))
                    .width(grow!())
                    .height(grow!())
                .end(), |c|{

                    if c.hovered() {
                        c.text(text, text_config.clone().color(cfg.hovered_text_color).end());
                        hovered = true;
                    }
                    else {
                        c.text(text, text_config.end());
                    }


            });
    });

    return hovered && (pointer_state.is_mouse_down || pointer_state.is_touch_down);
}
