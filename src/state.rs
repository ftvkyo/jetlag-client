use crate::map::MapState;



#[derive(Default, Clone)]
pub struct AppState {
    pub debug_enabled: bool,
    pub map: MapState
}

// State calculated during update, based on current State, before rendering
#[derive(Default)]
pub struct DerivedState {

}

pub struct StateBundle<'a> {
    pub cur_state: &'a AppState,
    pub next_state: &'a mut AppState,
    pub derived_state: &'a DerivedState
}
