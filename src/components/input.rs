use crate::{app::RenderContext, custom_clay_elements::{ClayScope, CustomData, Dec, InputData}};

/// Render an input element, returns the updated value if it was updated this frame
pub fn render_input<'a>(clay: &mut ClayScope<'a>, render_context: &RenderContext<'a>, id: &str, input_data: InputData, f: impl FnOnce(&mut Dec<'a>)) -> Option<&'a String>{
    
    let input_id = clay.id(id); 

    let input_data = render_context.bump.alloc(CustomData::Input(input_data));

    let mut dec = Dec::new();
    dec.id(input_id);
    f(&mut dec);

    clay.with(dec.custom_element(input_data), |_|{});

    if let Some(v) = render_context.input_update_lookup.get(&input_id.id.id){
        return Some(&v.value);
    }

    return None;
}
