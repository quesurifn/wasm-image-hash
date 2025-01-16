mod utils;

use js_sys::{Uint8Array, JsString};
use wasm_bindgen::prelude::*;


#[wasm_bindgen]
extern "C" {
    fn alert(s: &str);
}

#[wasm_bindgen]
pub fn greet() {
    alert("Hello, wasm-image-hash!");
}

#[wasm_bindgen]
pub fn hash_image(image_array: js_sys::Uint8Array) -> JsString {

}