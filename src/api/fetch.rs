use std::{ops::Add, pin::Pin, sync::LazyLock, task::{Context, Poll}};
use js_sys::{Object, Reflect};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Headers, Request, RequestInit, Response, window};
use crate::log;

#[derive(Default)]
pub enum PollState<A, B> {
    #[default]
    Idle,
    Running(Pin<Box<dyn Future<Output = Result<A, B>>>>),
    Done(Result<A, B>),
}

impl<A, B, F> From<F> for PollState<A, B>
    where F : Future<Output = Result<A, B>> + 'static
{
    fn from(value: F) -> Self {
        PollState::Running(Box::pin(value))
    }
}

pub enum PollResult<'a, A, B> {
    Idle,
    Loading,
    Ok(&'a mut A),
    Err(&'a B),
}

impl<A, B> PollState<A, B> {

    pub fn into_result(&mut self) -> PollResult<A, B>{
        match self {
            PollState::Idle => {PollResult::Idle},
            PollState::Running(_) => {PollResult::Loading}
            PollState::Done(r) => {
                match r {
                    Ok(s) => {PollResult::Ok(s)},
                    Err(e) => {PollResult::Err(e)}
                }
            },
        }
    }

}

// impl<A, B, F: Future<Output = Result<A, B>> + 'static> From<F> for PollState<A, B>{
//     fn from(value: F) -> Self {
//         todo!()
//     }
// }

pub fn create_future<A, B, F: Future<Output = Result<A, B>> + 'static, Func: FnOnce() -> F > (poll_state: &mut PollState<A, B>, create: Func) {
    // let fetch_task: impl Future<Output = Result<A, B>> = create();
    *poll_state = PollState::Running(Box::pin(create()));
}

pub fn  create_or_poll_future<A, B, F: Future<Output = Result<A, B>> + 'static, Func: FnOnce() -> F > (poll_state: &mut PollState<A, B>, cx: &mut Context, create: Func) {

    match poll_state {
        PollState::Idle => {
            // let fetch_task: impl Future<Output = Result<A, B>> = create();
            *poll_state = PollState::Running(Box::pin(create()));
        },
        PollState::Running(f) => {

            match f.as_mut().poll(cx) {
                Poll::Ready(p) => {
                    *poll_state = PollState::Done(p);
                },
                Poll::Pending => {}
            }
        },
        PollState::Done(_) => {
        }
    }

}



pub fn poll_future<A, B> (poll_state: &mut PollState<A, B>, cx: &mut Context) {

    match poll_state {
        PollState::Idle => {
           
        },
        PollState::Running(f) => {

            match f.as_mut().poll(cx) {
                Poll::Ready(p) => {
                    *poll_state = PollState::Done(p);
                },
                Poll::Pending => {}
            }
        },
        PollState::Done(_) => {
        }
    }

}

pub enum FetchJsonErrors {
    NetworkError(JsValue),
    ValueError,
    DeserializeError(serde_json::Error),
}

impl From<JsValue> for FetchJsonErrors {
    fn from(value: JsValue) -> Self {
       FetchJsonErrors::NetworkError(value)
    }
}

impl From<serde_json::Error> for FetchJsonErrors {
    fn from(value: serde_json::Error) -> Self {
        FetchJsonErrors::DeserializeError(value)
    }
}

pub fn fetch_json<'a, 'b, T>(url: &'a str) -> impl Future<Output = Result<T, FetchJsonErrors>> + use<'b, T> 
    where T : serde::de::DeserializeOwned
{
    let opts = RequestInit::new();
    opts.set_method("GET");

    let request = Request::new_with_str_and_init(url, &opts);

    (async |req| {
        match req {
            Ok(r) => { return fetch_json_with_request::<T>(r).await; },
            Err(_) => { 
                return Result::<T, FetchJsonErrors>::Err( FetchJsonErrors::ValueError );
            },
        };
    })(request)
}

static CONTENT_TYPE_STR: LazyLock<JsValue> = LazyLock::new(|| JsValue::from_str("Content-Type"));
static APP_JSON_STR: LazyLock<JsValue> = LazyLock::new(|| JsValue::from_str("application/json"));



pub fn fetch_json_with_body<'a, 'b, T>(url: &'a str, body: &'a str) -> impl Future<Output = Result<T, FetchJsonErrors>> + use<'b, T> 
    where T : serde::de::DeserializeOwned
{
    let opts = RequestInit::new();
    opts.set_method("POST");
    opts.set_body(&JsValue::from_str(body));

    let headers = Object::new();

    Reflect::set(&headers, &CONTENT_TYPE_STR, &APP_JSON_STR);

    opts.set_headers(&headers);

    let request = Request::new_with_str_and_init(url, &opts);

    (async |req| {
        match req {
            Ok(r) => { return fetch_json_with_request::<T>(r).await; },
            Err(e) => { 

                web_sys::console::log_1(&JsValue::from_str("Error fetching"));
                web_sys::console::log_1(&e);

                return Result::<T, FetchJsonErrors>::Err( FetchJsonErrors::ValueError );
            },
        };
    })(request)
}



pub async fn fetch_json_with_request<T>(request: Request) -> Result<T, FetchJsonErrors>
    where T : serde::de::DeserializeOwned,
         
{
    let window = window().unwrap();
    let resp: Response = JsFuture::from(
        window.fetch_with_request(&request)
    ).await?.dyn_into()?;

    let response = JsFuture::from(resp.text()?).await?;

    match response.as_string(){
        Some(json) => {
            let res: T = serde_json::from_str(&json)?;
            return Ok(res);
        },
        None => {
            log!("Response empty");
            return Err(FetchJsonErrors::ValueError);

        }
    }

}

#[wasm_bindgen]
pub async fn fetch_text(url: &str) -> Result<String, JsValue> {
    let opts = RequestInit::new();
    opts.set_method("GET");

    let request = Request::new_with_str_and_init(url, &opts)?;
    let window = window().unwrap();
    let resp: Response = JsFuture::from(
        window.fetch_with_request(&request)
    ).await?.dyn_into()?;

    let text = JsFuture::from(resp.text()?).await?;

    match text.as_string(){
        None => {return Ok(String::from(""))}
        Some(s) => {return Ok(s)}
    }

}