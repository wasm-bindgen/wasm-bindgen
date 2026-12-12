use wasm_bindgen::prelude::*;

/// A boolean beside strings.
#[wasm_bindgen]
#[derive(Copy, Clone)]
pub enum ModeKind {
    True = true,
    X = "x",
    Y = "y",
}

#[wasm_bindgen]
#[derive(Copy, Clone)]
pub enum DigitsKind {
    Auto = "auto",
    Zero = 0,
    One = 1,
    NegOne = -1,
    Half = 0.5,
}

#[wasm_bindgen]
pub enum Width {
    Auto = "auto",
    False = false,
    Px(f64),
}

#[wasm_bindgen]
extern "C" {
    fn imported_mode(mode: ModeKind) -> Option<DigitsKind>;
}

#[wasm_bindgen]
pub fn mode_echo(mode: ModeKind) -> ModeKind {
    imported_mode(mode);
    mode
}

#[wasm_bindgen]
pub fn option_digits_echo(digits: Option<DigitsKind>) -> Option<DigitsKind> {
    digits
}

#[wasm_bindgen]
pub fn digits_vec_echo(digits: Vec<DigitsKind>) -> Vec<DigitsKind> {
    digits
}

#[wasm_bindgen]
pub fn width_echo(width: Width) -> Width {
    width
}

#[wasm_bindgen]
pub struct Options {
    pub mode: ModeKind,
    pub digits: Option<DigitsKind>,
}
