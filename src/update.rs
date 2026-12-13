use crate::{api::{data_store::DataStore, fetch::{PollResult, PollState}}, app::PersistentStorage, state::{AppState, UserLoggedInState, UserState}};

pub fn update(data_store: &mut DataStore, state: &mut AppState, persistent_storage: &mut PersistentStorage) {

    data_store.poll_all();


    if let PollResult::Ok(login_res) = data_store.user.into_result() {
        persistent_storage.token = login_res.token.clone();
        persistent_storage.refresh_token = login_res.refreshToken.clone();
        persistent_storage.is_dirty = true;
        data_store.user = PollState::Idle;
    }

    if persistent_storage.token != "" {
        state.user_state = UserState::LoggedIn(UserLoggedInState{});
    }

}