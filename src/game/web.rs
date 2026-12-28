//! O que o jogo pede ao navegador: guardar o progresso e dizer se a tela é de toque.
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_namespace = localStorage, js_name = getItem)]
    fn get_item(key: &str) -> Result<Option<String>, JsValue>;
    #[wasm_bindgen(catch, js_namespace = localStorage, js_name = setItem)]
    fn set_item(key: &str, value: &str) -> Result<(), JsValue>;

    type Media;
    #[wasm_bindgen(js_name = matchMedia)]
    fn match_media(query: &str) -> Media;
    #[wasm_bindgen(method, getter)]
    fn matches(this: &Media) -> bool;
}

/// O armazenamento é do site inteiro: o nome do jogo separa o que é dele.
fn key(path: &str) -> String {
    format!("cristais2/{path}")
}

pub fn read(path: &str) -> Option<String> {
    get_item(&key(path)).ok()?
}

/// Falso quando o navegador não deixa guardar, como em algumas janelas anônimas.
pub fn write(path: &str, text: &str) -> bool {
    set_item(&key(path), text).is_ok()
}

/// O ponteiro principal deste aparelho é o dedo?
pub fn fingers() -> bool {
    match_media("(pointer: coarse)").matches()
}
