use std::task::Context;

use crate::api::{fetch::{FetchJsonErrors, PollState, poll_future}, user_api::LoginResult};

#[derive(Default)]
pub struct DataStore {

    pub user: PollState<LoginResult, FetchJsonErrors>

}

impl DataStore {

    pub fn poll_all(&mut self){

        let waker = futures::task::noop_waker();
        let mut cx = Context::from_waker(&waker);

        poll_future(&mut self.user, &mut cx); 
    }

}