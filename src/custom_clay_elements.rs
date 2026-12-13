use std::sync::LazyLock;
use clay_layout::{ClayLayoutScope, Declaration, render_commands::Custom, renderers::html::JsSerializable};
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

pub struct InputData {
    pub input_type: String,
    pub hint: String,
    pub value: String
}

impl InputData {
    pub fn new(input_type: String, hint: String, value: String) -> InputData {
        InputData{
           input_type,
           hint,
           value
        }       
    }

    pub fn from_str(input_type: &str, hint: &str, value: &str) -> InputData {
        InputData{
           input_type: String::from(input_type),
           hint: String::from(hint),
           value: String::from(value),
        }       
    }
}

#[derive(Hash)]
pub enum CustomData {

    Input(InputData)

}

static TYPE_STR: LazyLock<JsValue> = LazyLock::new(|| JsValue::from_str("t"));
static INPUT_STR: LazyLock<JsValue> = LazyLock::new(|| JsValue::from_str("INPUT"));

static INPUT_TYPE_STR: LazyLock<JsValue> = LazyLock::new(|| JsValue::from_str("inputType"));
static HINT_STR: LazyLock<JsValue> = LazyLock::new(|| JsValue::from_str("hint"));
static VALUE_STR: LazyLock<JsValue> = LazyLock::new(|| JsValue::from_str("value"));


impl JsSerializable for CustomData {
    fn to_js(&self) -> Result<Option<JsValue>, wasm_bindgen::prelude::JsValue> {

        let res = Object::new();
        
        match self {
            CustomData::Input(e) => {

                Reflect::set(
                    &res,
                    &TYPE_STR,
                    &INPUT_STR,
                )?;

                Reflect::set(
                    &res,
                    &INPUT_TYPE_STR,
                    &JsValue::from(e.input_type.as_str()),
                )?;

                Reflect::set(
                    &res,
                    &HINT_STR,
                    &JsValue::from(e.hint.as_str()),
                )?;

                Reflect::set(
                    &res,
                    &VALUE_STR,
                    &JsValue::from(e.value.as_str()),
                )?;
            }
        };

        Ok(Some(res.into()))
    }
}

impl Hash for InputData {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.input_type.hash(state);
        self.value.hash(state);
        self.hint.hash(state);
    }
}

// Alias for full ClayLayoutScope
pub type ClayScope<'a> = ClayLayoutScope<'a, 'a, ImageData, CustomData>;
pub type Dec<'a> = Declaration<'a, ImageData, CustomData>;
