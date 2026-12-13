use clay_layout::layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding};
use clay_layout::{Declaration, grow};
use crate::api::data_store::DataStore;
use crate::app::{DataContext, RenderContext};
use crate::custom_clay_elements::ClayScope ;
use crate::state::{StateBundle, UserState};
use crate::views::login::render_login;
use crate::views::main_menu::render_main_menu;


pub fn render_layout<'a>(clay: &mut ClayScope<'a>, render_context: RenderContext<'a>, state: StateBundle, data_store: DataContext){
    
    clay.with(&Declaration::new()
        .id(clay.id("root"))
            .layout()
                .width(grow!())
                .height(grow!())
                .direction(LayoutDirection::TopToBottom)
                .child_alignment(Alignment::new(LayoutAlignmentX::Center, LayoutAlignmentY::Top))
            .end()
            .background_color((0x11, 0x11, 0x11).into()),
        // ), 
        |c| {

            match state.cur_state.user_state {
                UserState::LoggedOut(_) => {
                    render_login(c, render_context, state, data_store);
                },
                UserState::LoggedIn(_) => {
                    render_main_menu(c, render_context, state);
                },
            }
           


            // render_map(c, &state.cur_state.map, &mut state.next_state.map, pointer_state, "map", bump);
        });

}

