use js_sys::{ArrayBuffer, DataView, Int8Array, Uint8ArrayLike, Uint8ClampedArrayLike};

fn assert_uint8_array<T: Uint8ArrayLike>() {}
fn assert_uint8_clamped_array<T: Uint8ClampedArrayLike>() {}

fn main() {
    assert_uint8_array::<ArrayBuffer>();
    assert_uint8_array::<DataView>();
    assert_uint8_array::<Int8Array>();
    assert_uint8_array::<&[i8]>();
    assert_uint8_clamped_array::<&[u8]>();
}
