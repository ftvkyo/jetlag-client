use bumpalo::Bump;
use clay_layout::layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection};
use clay_layout::text::TextConfig;
use clay_layout::{ClayLayoutScope, Color, Declaration, grow};

use crate::app::PointerData;
use crate::custom_clay_elements::ImageData;
use crate::map::{MapViewPort, render_map};
use crate::state::{AppState, StateBundle};


pub fn render_layout<'a>(clay: &mut ClayLayoutScope<'a, 'a, ImageData, ()>, state: StateBundle, pointer_state: &PointerData, bump: &'a Bump){
    
    let default_text = TextConfig { color: Color::rgb(0.0, 0.0, 0.0), font_id: 1, font_size: 14, ..Default::default() };

    clay.with(&Declaration::new()
        .id(clay.id("some text"))
            .layout()
                .width(grow!())
                .height(grow!())
                .direction(LayoutDirection::TopToBottom)
                .child_alignment(Alignment::new(LayoutAlignmentX::Center, LayoutAlignmentY::Top))
            .end()
            .background_color((0x11, 0x11, 0x11).into()),
        // ), 
        |c| {
            c.text("Test", default_text.end());

            render_map(c, &state.cur_state.map, &mut state.next_state.map, pointer_state, "map", bump);
        });

    
}

