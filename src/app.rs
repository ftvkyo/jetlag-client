use std::{cell::Cell, collections::{HashMap, HashSet}, sync::LazyLock};
use bumpalo::Bump;
use clay_layout::{Clay, math::{Dimensions, Vector2}, renderers::html::{CommandState, serialize_changed_render_commands, set_measure_text}, text::TextConfig};
use js_sys::{Function, Object, Reflect};
use serde::Deserialize;
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};
use crate::{api::data_store::DataStore, custom_clay_elements::{CustomData, ImageData}, layout::render_layout, map::{MapState, MapViewPort}, state::{AppState, DerivedState, StateBundle}, style::Style, update::update};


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

#[wasm_bindgen(getter_with_clone)]
#[derive(Default, Clone)]
pub struct InputUpdate {
    pub id: u32,
    pub value: String,
}

#[wasm_bindgen]
impl InputUpdate{
    #[wasm_bindgen(constructor)]
    pub fn new(id: u32, value: String) -> InputUpdate {
       return InputUpdate { id, value };
    }
}

#[wasm_bindgen(getter_with_clone)]
#[derive(Default, serde::Deserialize, serde::Serialize)]
pub struct PersistentStorage {
    pub token: String,
    pub refresh_token: String,
    pub is_dirty: bool
}

static RENDER_COMMANDS_STR: LazyLock<JsValue> = LazyLock::new(|| {JsValue::from_str("renderCommands")});
static DELETED_STR: LazyLock<JsValue> = LazyLock::new(|| {JsValue::from_str("deleted")});
static UPDATED_PERSISTENT_VALUES_STR: LazyLock<JsValue> = LazyLock::new(|| {JsValue::from_str("updatedPersistentValues")});


pub struct RenderContext<'a> {
    pub pointer_state: &'a PointerData,
    pub bump: &'a Bump,
    pub key_press_lookup: &'a HashSet::<String>,
    pub input_update_lookup: &'a HashMap::<u32, InputUpdate>,
    pub style: &'a Style,
    pub base_url: &'a String,
}

pub struct DataContext<'a> {
    pub data_store: &'a mut DataStore,
    pub persistent_storage: &'a mut PersistentStorage,
}

#[wasm_bindgen]
pub struct App {
    clay: Cell<Clay>,
    command_cache: Cell<HashMap<u64, CommandState>>,
    state: Cell<AppState>,
    next_state: Cell<AppState>,
    derived_state: Cell<DerivedState>,
    // Arena memory that can be used to allocate things during rendering (gets freed after rendering)
    bump: Bump,      
    data_store: DataStore,
    persistent_storage: PersistentStorage,
}

#[wasm_bindgen]
impl App{

    #[wasm_bindgen(constructor)]
    pub fn new(persistent_storage_val: JsValue) -> App {

        let clay = Clay::new((800., 600.).into());

        let persistent_storage = serde_wasm_bindgen::from_value(persistent_storage_val).unwrap_or(PersistentStorage::default());
        
        return App { 
            clay: Cell::new(clay),
            command_cache: Cell::default(),
            state: Cell::new(AppState { map: MapState { view_port: MapViewPort{lat: 55.966429, lon: -3.177097, zoom: 9.0}, ..Default::default()}, ..Default::default() }),
            next_state: Cell::default(), 
            derived_state: Cell::default(),
            bump: Bump::with_capacity(10e3 as usize), // Alloc 10kb of bump initially
            data_store: DataStore::default(),
            persistent_storage
        };
    }

    #[wasm_bindgen]
    pub fn set_measure_text(&mut self, measure_text_callback: Function){
        set_measure_text(self.clay.get_mut(), measure_text_callback);
    }

    #[wasm_bindgen]
    pub fn clay_render(&mut self, width: f32, height: f32, pointer_state: PointerData, key_presses: Vec<String>, input_updates: Vec<InputUpdate>, delta_time: f32) -> Object {
        
        self.bump.reset();
        let bump = &self.bump;

        let state = self.state.get_mut();
        let derived_state = self.derived_state.get_mut();
        let data_store = &mut self.data_store;
        let clay = self.clay.get_mut();
        let persistent_storage = &mut self.persistent_storage;

        let key_press_lookup = HashSet::<String>::from_iter(key_presses);
        let mut input_update_lookup = HashMap::<u32, InputUpdate>::with_capacity(input_updates.len());
        for u in input_updates{
            input_update_lookup.insert(u.id, u);
        }
        
        handle_global_key_presses(state, &key_press_lookup);
        update_clay_state(clay, width, height, &pointer_state, state.debug_enabled, delta_time);

        update(data_store, state, derived_state);

        self.next_state.replace(state.clone());
        let next_state = self.next_state.get_mut();

        let render_context = RenderContext { 

            pointer_state: &pointer_state,
            bump: bump,
            key_press_lookup: &key_press_lookup,
            input_update_lookup: &input_update_lookup,
            style: &Style::default(),
            base_url: &String::from("https://localhost:5001"),
        };

         let state_bundle = StateBundle {
            cur_state: state,
            next_state,
            derived_state
        };

        let data_context = DataContext {
            persistent_storage,
            data_store,
        };

        let mut clay = clay.begin::<ImageData, CustomData>();
        render_layout(&mut clay, render_context, state_bundle, data_context);
        let render_commands = clay.end();

        self.state.replace(next_state.clone());

        let res = Object::new();

        let cmd_cache = self.command_cache.get_mut();

        let (arr, del_arr) = serialize_changed_render_commands(render_commands, cmd_cache);

        Reflect::set(&res, &RENDER_COMMANDS_STR, &arr).unwrap();
        Reflect::set(&res, &DELETED_STR, &del_arr).unwrap();

        if self.persistent_storage.is_dirty{
            self.persistent_storage.is_dirty = false;
            Reflect::set(&res, &UPDATED_PERSISTENT_VALUES_STR, &serde_wasm_bindgen::to_value(&self.persistent_storage).unwrap_or_default()).unwrap();
        }


        return res;
    }

}

fn update_clay_state(clay: &mut Clay, width: f32, height: f32, pointer_data: &PointerData, debug_enabled: bool, delta_time: f32){

    clay.set_layout_dimensions(Dimensions { width, height });
    clay.pointer_state(Vector2 {x: pointer_data.mouse_position_x, y: pointer_data.mouse_position_y}, pointer_data.is_mouse_down);
    clay.update_scroll_containers(true, Vector2 { x: pointer_data.mouse_wheel_x, y: pointer_data.mouse_wheel_y }, delta_time);
    clay.set_debug_mode(debug_enabled);

}


fn handle_global_key_presses(state: &mut AppState, key_presses: &HashSet<String>){
    if key_presses.contains("d") {
        state.debug_enabled = !state.debug_enabled;
    }
}

