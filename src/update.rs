use crate::{api::data_store::{self, DataStore}, state::{AppState, DerivedState}};

pub fn update(data_store: &mut DataStore, state: &AppState, derived_state: &mut DerivedState) {

    data_store.poll_all();

}