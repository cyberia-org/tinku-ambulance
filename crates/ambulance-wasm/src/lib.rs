use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn services_json(category: &str) -> String {
    ambulance_core::services_json(category)
}

#[wasm_bindgen]
pub fn checklist_count(ids_csv: &str) -> usize {
    ambulance_core::checklist_count(ids_csv)
}

#[wasm_bindgen]
pub fn address() -> String {
    ambulance_core::ADDRESS.to_string()
}

#[wasm_bindgen]
pub fn plus_code() -> String {
    ambulance_core::PLUS_CODE.to_string()
}
