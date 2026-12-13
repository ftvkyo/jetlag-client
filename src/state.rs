use crate::{api::{data_store::DataStore, user_api::RegisterModel}, map::MapState};

#[derive(Default, Clone, PartialEq)]
pub enum MainMenuTabs {
    #[default]
    JoinGame,
    CreateGame,
    EditTemplate
}

#[derive(Default, Clone)]
pub struct MainMenuState {
    pub game_code: String,
    pub name: String,
    pub tab: MainMenuTabs
}

pub enum MainViews {
    Join,
    Game
}

#[derive(Default, Clone, PartialEq)]
pub enum LoginTabs {
    #[default]
    Login,
    Register,
}

#[derive(Default, Clone)]
pub struct RegisterValues {
    pub password: String,
    pub email: String,
    pub display_name: String,
}

#[derive(Default, Clone)]
pub struct LoginValues {
    pub email: String,
    pub password: String,
}

#[derive(Default, Clone)]
pub struct UserLoggedOutState {
    pub tab: LoginTabs,

    pub register_model: RegisterValues,

    pub login_model: LoginValues,
}

#[derive(Default, Clone)]
pub struct UserLoggedInState {

}

#[derive(Clone)]
pub enum UserState {
    LoggedOut(UserLoggedOutState),
    LoggedIn(UserLoggedInState),
}

impl Default for UserState {
    fn default() -> Self {
        Self::LoggedOut(UserLoggedOutState::default())
    }
}

#[derive(Default, Clone)]
pub struct AppState {

    pub debug_enabled: bool,

    pub join_state: MainMenuState,

    pub user_state: UserState,

    pub map: MapState,
}

// State calculated during update, based on current State, before rendering
#[derive(Default)]
pub struct DerivedState {

}

pub struct StateBundle<'a, T = AppState> {
    pub cur_state: &'a T,
    pub next_state: &'a mut T,
    // pub derived_state: &'a TDerived,
}
