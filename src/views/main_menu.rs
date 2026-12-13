use clay_layout::{fit, fixed, grow, layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding}};

use crate::{app::RenderContext, components::{button::{ButtonConfig, render_button}, input::render_input, tabs::render_tabs}, custom_clay_elements::{ClayScope, Dec, InputData}, state::{MainMenuTabs, StateBundle}};



pub fn render_main_menu<'a>(clay: &mut ClayScope<'a>, render_context: RenderContext<'a>, state: StateBundle){

    let main_menu_tabs =  vec![
        (MainMenuTabs::JoinGame, "Join Game"),
        (MainMenuTabs::CreateGame, "New Game"),
        (MainMenuTabs::EditTemplate, "Templates"),
        ];

    clay.with(Dec::new()
        .layout()
            .height(grow!())
            .width(fit!(400.0))
            .padding(Padding::horizontal(20))
            .direction(LayoutDirection::TopToBottom)
            .child_alignment(Alignment{ x: LayoutAlignmentX::Left, y: LayoutAlignmentY::Center })
            .child_gap(20)
        .end(), |c| {

            if let Some(new_tab) = render_tabs(c, &render_context, main_menu_tabs, &state.cur_state.join_state.tab){
                state.next_state.join_state.tab = new_tab;
            }

            match state.cur_state.join_state.tab {
                MainMenuTabs::JoinGame => {
                    render_join_game(c, render_context, state);
                },
                MainMenuTabs::CreateGame => {
                    render_templates(c, render_context, state);
                },
                MainMenuTabs::EditTemplate => {

                },
            }
                              

    });

}

fn render_join_game<'a>(c: &mut ClayScope<'a>, render_context: RenderContext<'a>, state: StateBundle){

    c.text("Game Code:", render_context.style.default_text().end());

    render_input(c, &render_context, "input.game_code", InputData::from_str("text", "Name", ""), |e|{ 
        e.layout()
            .width(grow!())
            .height(fixed!(render_context.style.default_text().font_size as f32 * 1.6))
        .end();
    });

    c.text("Name:", render_context.style.default_text().end());

    render_input(c, &render_context, "input.name", InputData::from_str("text", "Name", ""), |e|{ 
        e.layout()
            .width(grow!())
            .height(fixed!(render_context.style.default_text().font_size as f32 * 1.6))
        .end();
    });

    c.text(" ", render_context.style.default_text().end());


    // c.with(&Dec::new().layout().height(fit!(20.0)).end(), |_|{});

    render_button(c, "Join", &ButtonConfig::default(), &render_context.style.default_text(), render_context.pointer_state); 
}


fn render_templates<'a>(c: &mut ClayScope<'a>, render_context: RenderContext<'a>, state: StateBundle){

    

}
