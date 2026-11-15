use std::{cell::Cell, collections::{HashMap, HashSet}, sync::LazyLock};
use bumpalo::Bump;
use clay_layout::{Clay, math::{Dimensions, Vector2}, renderers::html::{CommandState, serialize_changed_render_commands, set_measure_text}};
use js_sys::{Function, Object, Reflect};
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};
use crate::{custom_clay_elements::ImageData, layout::render_layout, map::{MapState, MapViewPort}, state::{AppState, DerivedState, StateBundle}, update::update};


#[wasm_bindgen]
#[derive(Default, Clone)]
pub struct PointerData {
    pub mouse_wheel_x: f32,
    pub mouse_wheel_y: f32,
    pub mouse_position_x: f32,
    pub mouse_position_y: f32,
    pub is_touch_down: bool,
    pub is_mouse_down: bool,
}

#[wasm_bindgen]
impl PointerData{
    #[wasm_bindgen(constructor)]
    pub fn new() -> PointerData {
        return PointerData::default();
    }
}


static RENDER_COMMANDS_STR: LazyLock<JsValue> = LazyLock::new(|| {JsValue::from_str("renderCommands")});
static DELETED_STR: LazyLock<JsValue> = LazyLock::new(|| {JsValue::from_str("deleted")});

#[wasm_bindgen]
pub struct App {
    clay: Cell<Clay>,
    command_cache: Cell<HashMap<u64, CommandState>>,
    state: Cell<AppState>,
    next_state: Cell<AppState>,
    derived_state: Cell<DerivedState>,
    // Arena memory that can be used to allocate things during rendering (gets freed after rendering)
    bump: Bump,          
}

#[wasm_bindgen]
impl App{

    #[wasm_bindgen(constructor)]
    pub fn new() -> App{

        let clay = Clay::new((800., 600.).into());
        
        return App { 
            clay: Cell::new(clay),
            command_cache: Cell::default(),
            state: Cell::new(AppState { map: MapState { view_port: MapViewPort{lat: 55.966429, lon: -3.177097, zoom: 9.0}, ..Default::default()}, ..Default::default() }),
            next_state: Cell::default(), 
            derived_state: Cell::default(),
            bump: Bump::with_capacity(10e3 as usize) // Alloc 10kb of bump initially
        };
    }

    #[wasm_bindgen]
    pub fn set_measure_text(&mut self, measure_text_callback: Function){
        set_measure_text(self.clay.get_mut(), measure_text_callback);
    }

    #[wasm_bindgen]
    pub fn clay_render(&mut self, width: f32, height: f32, pointer_state: PointerData, key_presses: Vec<String>, delta_time: f32) -> Object {
        
        let bump = &self.bump;

        let state = self.state.get_mut();
        let derived_state = self.derived_state.get_mut();
        // let next_state = self.next_state.get_mut();
        let clay = self.clay.get_mut();

        let key_press_lookup = HashSet::<String>::from_iter(key_presses);
        
        handle_global_key_presses(state, key_press_lookup);
        update_clay_state(clay, width, height, &pointer_state, state.debug_enabled, delta_time);

        update(state, derived_state);

        self.next_state.replace(state.clone());
        let next_state = self.next_state.get_mut();

        let state_bundle = StateBundle { 
            cur_state: state,
            next_state: next_state,
            derived_state: derived_state 
        };

        let mut clay = clay.begin::<ImageData, ()>();
        render_layout(&mut clay, state_bundle, &pointer_state, bump);
        let render_commands = clay.end();

        self.state.replace(next_state.clone());

        let res = Object::new();

        let cmd_cache = self.command_cache.get_mut();

        let (arr, del_arr) = serialize_changed_render_commands(render_commands, cmd_cache);

        Reflect::set(&res, &RENDER_COMMANDS_STR, &arr).unwrap();
        Reflect::set(&res, &DELETED_STR, &del_arr).unwrap();

        drop(clay);
        self.bump.reset();

        return res;
    }

}

fn update_clay_state(clay: &mut Clay, width: f32, height: f32, pointer_data: &PointerData, debug_enabled: bool, delta_time: f32){

    clay.set_layout_dimensions(Dimensions { width, height });
    clay.pointer_state(Vector2 {x: pointer_data.mouse_position_x, y: pointer_data.mouse_position_y}, pointer_data.is_mouse_down);
    clay.update_scroll_containers(true, Vector2 { x: pointer_data.mouse_wheel_x, y: pointer_data.mouse_wheel_y }, delta_time);
    clay.set_debug_mode(debug_enabled);

}


fn handle_global_key_presses(state: &mut AppState, key_presses: HashSet<String>){
    if key_presses.contains("d") {
        state.debug_enabled = !state.debug_enabled;
    }
}

