use std::sync::LazyLock;
use clay_layout::renderers::html::JsSerializable;
use js_sys::{Object, Reflect};
use wasm_bindgen::JsValue;
use std::hash::Hash;

pub struct ImageData {
    pub source: String,
}

static SOURCE_STR: LazyLock<JsValue> = LazyLock::new(|| JsValue::from_str("source"));

impl JsSerializable for ImageData {
    fn to_js(&self) -> Result<Option<JsValue>, wasm_bindgen::prelude::JsValue> {

        let res = Object::new();
        
        Reflect::set(
            &res,
            &SOURCE_STR,
            &JsValue::from(self.source.as_str()),
        )?;

        Ok(Some(res.into()))
    }
}

impl Hash for ImageData {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.source.hash(state);
    }
}
