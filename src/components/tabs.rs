use clay_layout::{Color, grow};

use crate::{app::RenderContext, custom_clay_elements::{ClayScope, Dec}};


pub fn render_tabs<'a, TChoices>(clay: &mut ClayScope<'a>, render_context: &RenderContext<'a>, choices: Vec<(TChoices, &str)>, selected: &TChoices) -> Option<TChoices>
    where TChoices: PartialEq<TChoices> 
{

    let mut res = None;

    clay.with(&Dec::new()
        .layout()
            .width(grow!())
            .child_gap(20)
        .end(), |c|{

            for choice in choices{
                c.with(&Dec::new()
                    .border()
                        .bottom(if *selected == choice.0 {2} else {0} )
                        .color(Color::u_rgb(255, 255, 255))
                    .end(), |c| {

                        c.text(choice.1, render_context.style.default_text().end());

                        if c.hovered() && (render_context.pointer_state.is_mouse_down || render_context.pointer_state.is_touch_down){
                            res = Some(choice.0);
                        }

                });
            }

    });

    return res;

}
