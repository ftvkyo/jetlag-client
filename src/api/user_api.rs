use serde::Serialize;
use sha2::{Digest, Sha512};
use wasm_bindgen::JsValue;
use web_sys::{Request, RequestInit};

use crate::api::fetch::{FetchJsonErrors, fetch_json, fetch_json_with_body, fetch_json_with_request};

use std::fmt::Write;

fn hex_encode(data: &[u8]) -> String {
    let mut s = String::with_capacity(data.len() * 2);
    for b in data {
        write!(s, "{b:02x}").unwrap();
    }
    s
}

#[derive(serde::Deserialize, Clone)]
pub struct LoginResult {
    pub token: String,
    pub refreshToken: String
}

#[derive(serde::Serialize, Default, Clone)]
pub struct RegisterModel {
    pub displayName: String,
    pub email: String,
    pub passwordHash: String
}


#[derive(serde::Serialize, Default, Clone)]
pub struct LoginModel {
    pub email: String,
    pub passwordHash: String
}

pub fn hash_password(password: &str, user_name: &str) -> String{

    let mut hasher = Sha512::new();
    hasher.update(format!("{}salt_is_tasty{}", password, user_name));
    let hash = hasher.finalize();
    String::from(hex_encode(&hash))
}

pub fn request_register<'a, 'b>(base_url: &'a str, register_model: &RegisterModel) -> impl Future<Output = Result<LoginResult, FetchJsonErrors>> + use<'b> {
    
    let url = format!("{}/api/user/create", base_url);

    let serialized = serde_json::to_string(register_model).unwrap();
    
    let res = fetch_json_with_body(&url, serialized.as_str());

    return res;
}

pub fn request_login<'a, 'b>(base_url: &'a str, register_model: &LoginModel) -> impl Future<Output = Result<LoginResult, FetchJsonErrors>> + use<'b> {
    
    let url = format!("{}/api/user/login", base_url);

    let serialized = serde_json::to_string(register_model).unwrap();
    
    let res = fetch_json_with_body(&url, serialized.as_str());

    return res;
}
