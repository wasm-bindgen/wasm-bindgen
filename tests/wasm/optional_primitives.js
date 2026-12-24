const wasm = require('wasm-bindgen-test.js');
const assert = require('assert');

const isWasm64 = () => typeof wasm.wasm64_return_usize === 'function';

const wasm64IsizeMin = Number(-(1n << 63n));
const wasm64IsizeMax = Number((1n << 63n) - 1n);
const wasm64UsizeMax = Number((1n << 64n) - 1n);

exports.optional_i32_js_identity = a => a;
exports.optional_u32_js_identity = a => a;
exports.optional_isize_js_identity = a => a;
exports.optional_usize_js_identity = a => a;
exports.nullable_usize_js_identity = a => a;
exports.optional_f32_js_identity = a => a;
exports.optional_f64_js_identity = a => a;
exports.optional_i8_js_identity = a => a;
exports.optional_u8_js_identity = a => a;
exports.optional_i16_js_identity = a => a;
exports.optional_u16_js_identity = a => a;
exports.optional_i64_js_identity = a => a;
exports.optional_u64_js_identity = a => a;
exports.optional_i128_js_identity = a => a;
exports.optional_u128_js_identity = a => a;
exports.optional_bool_js_identity = a => a;
exports.optional_char_js_identity = a => a;

exports.js_works = () => {
    assert.strictEqual(wasm.optional_i32_identity(wasm.optional_i32_none()), undefined);
    assert.strictEqual(wasm.optional_i32_identity(wasm.optional_i32_zero()), 0);
    assert.strictEqual(wasm.optional_i32_identity(wasm.optional_i32_one()), 1);
    assert.strictEqual(wasm.optional_i32_identity(wasm.optional_i32_neg_one()), -1);
    assert.strictEqual(wasm.optional_i32_identity(wasm.optional_i32_min()), -2147483648);
    assert.strictEqual(wasm.optional_i32_identity(wasm.optional_i32_max()), 2147483647);
    assert.strictEqual(wasm.optional_i32_identity(2 ** 32), 0); // overflows 32 bits
    assert.strictEqual(wasm.optional_i32_identity(2 ** 32 + 1), 1); // overflows and wraps back around

    assert.strictEqual(wasm.optional_u32_identity(wasm.optional_u32_none()), undefined);
    assert.strictEqual(wasm.optional_u32_identity(wasm.optional_u32_zero()), 0);
    assert.strictEqual(wasm.optional_u32_identity(wasm.optional_u32_one()), 1);
    assert.strictEqual(wasm.optional_u32_identity(wasm.optional_u32_min()), 0);
    assert.strictEqual(wasm.optional_u32_identity(wasm.optional_u32_max()), 4294967295);
    assert.strictEqual(wasm.optional_u32_identity(2 ** 32), 0); // overflows 32 bits
    assert.strictEqual(wasm.optional_u32_identity(2 ** 32 + 1), 1); // overflows and wraps back around

    assert.strictEqual(wasm.optional_isize_identity(wasm.optional_isize_none()), undefined);
    assert.strictEqual(wasm.optional_isize_identity(wasm.optional_isize_zero()), 0);
    assert.strictEqual(wasm.optional_isize_identity(wasm.optional_isize_one()), 1);
    assert.strictEqual(wasm.optional_isize_identity(wasm.optional_isize_neg_one()), -1);
    assert.strictEqual(
        wasm.optional_isize_identity(wasm.optional_isize_min()),
        isWasm64() ? wasm64IsizeMin : -2147483648,
    );
    assert.strictEqual(
        wasm.optional_isize_identity(wasm.optional_isize_max()),
        isWasm64() ? wasm64IsizeMax : 2147483647,
    );
    assert.strictEqual(
        wasm.optional_isize_identity(2 ** 32),
        isWasm64() ? 2 ** 32 : 0,
    );
    assert.strictEqual(
        wasm.optional_isize_identity(2 ** 32 + 1),
        isWasm64() ? 2 ** 32 + 1 : 1,
    );

    assert.strictEqual(wasm.optional_usize_identity(wasm.optional_usize_none()), undefined);
    assert.strictEqual(wasm.optional_usize_identity(wasm.optional_usize_zero()), 0);
    assert.strictEqual(wasm.optional_usize_identity(wasm.optional_usize_one()), 1);
    assert.strictEqual(wasm.optional_usize_identity(wasm.optional_usize_min()), 0);
    assert.strictEqual(
        wasm.optional_usize_identity(wasm.optional_usize_max()),
        isWasm64() ? wasm64UsizeMax : 4294967295,
    );
    assert.strictEqual(
        wasm.optional_usize_identity(2 ** 32),
        isWasm64() ? 2 ** 32 : 0,
    );
    assert.strictEqual(
        wasm.optional_usize_identity(2 ** 32 + 1),
        isWasm64() ? 2 ** 32 + 1 : 1,
    );
    assert.strictEqual(wasm.nullable_usize_identity(null), null);
    assert.strictEqual(wasm.nullable_usize_identity(7), 7);
    if (isWasm64()) {
        // Every safe integer is a word here, so none can stand for an empty value.
        for (const n of [Number.MAX_SAFE_INTEGER, Number.MAX_SAFE_INTEGER - 1]) {
            assert.strictEqual(wasm.optional_usize_identity(n), n);
            assert.strictEqual(wasm.optional_isize_identity(n), n);
            assert.strictEqual(wasm.nullable_usize_identity(n), n);
        }
    }

    assert.strictEqual(wasm.optional_f32_identity(wasm.optional_f32_none()), undefined);
    assert.strictEqual(wasm.optional_f32_identity(wasm.optional_f32_zero()), 0);
    assert.strictEqual(wasm.optional_f32_identity(wasm.optional_f32_one()), 1);
    assert.strictEqual(wasm.optional_f32_identity(wasm.optional_f32_neg_one()), -1);
    assert.strictEqual(wasm.optional_f32_identity(2 ** 32), 2 ** 32); // 2^32 is exactly representable
    assert.strictEqual(wasm.optional_f32_identity(2 ** 32 + 1), 2 ** 32); // 2^32 + 1 is not and gets rounded

    assert.strictEqual(wasm.optional_f64_identity(wasm.optional_f64_none()), undefined);
    assert.strictEqual(wasm.optional_f64_identity(wasm.optional_f64_zero()), 0);
    assert.strictEqual(wasm.optional_f64_identity(wasm.optional_f64_one()), 1);
    assert.strictEqual(wasm.optional_f64_identity(wasm.optional_f64_neg_one()), -1);

    assert.strictEqual(wasm.optional_i8_identity(wasm.optional_i8_none()), undefined);
    assert.strictEqual(wasm.optional_i8_identity(wasm.optional_i8_zero()), 0);
    assert.strictEqual(wasm.optional_i8_identity(wasm.optional_i8_one()), 1);
    assert.strictEqual(wasm.optional_i8_identity(wasm.optional_i8_neg_one()), -1);
    assert.strictEqual(wasm.optional_i8_identity(wasm.optional_i8_min()), -128);
    assert.strictEqual(wasm.optional_i8_identity(wasm.optional_i8_max()), 127);

    assert.strictEqual(wasm.optional_u8_identity(wasm.optional_u8_none()), undefined);
    assert.strictEqual(wasm.optional_u8_identity(wasm.optional_u8_zero()), 0);
    assert.strictEqual(wasm.optional_u8_identity(wasm.optional_u8_one()), 1);
    assert.strictEqual(wasm.optional_u8_identity(wasm.optional_u8_min()), 0);
    assert.strictEqual(wasm.optional_u8_identity(wasm.optional_u8_max()), 255);

    assert.strictEqual(wasm.optional_i16_identity(wasm.optional_i16_none()), undefined);
    assert.strictEqual(wasm.optional_i16_identity(wasm.optional_i16_zero()), 0);
    assert.strictEqual(wasm.optional_i16_identity(wasm.optional_i16_one()), 1);
    assert.strictEqual(wasm.optional_i16_identity(wasm.optional_i16_neg_one()), -1);
    assert.strictEqual(wasm.optional_i16_identity(wasm.optional_i16_min()), -32768);
    assert.strictEqual(wasm.optional_i16_identity(wasm.optional_i16_max()), 32767);

    assert.strictEqual(wasm.optional_u16_identity(wasm.optional_u16_none()), undefined);
    assert.strictEqual(wasm.optional_u16_identity(wasm.optional_u16_zero()), 0);
    assert.strictEqual(wasm.optional_u16_identity(wasm.optional_u16_one()), 1);
    assert.strictEqual(wasm.optional_u16_identity(wasm.optional_u16_min()), 0);
    assert.strictEqual(wasm.optional_u16_identity(wasm.optional_u16_max()), 65535);

    assert.strictEqual(wasm.optional_i64_identity(wasm.optional_i64_none()), undefined);
    assert.strictEqual(wasm.optional_i64_identity(wasm.optional_i64_zero()), BigInt('0'));
    assert.strictEqual(wasm.optional_i64_identity(wasm.optional_i64_one()), BigInt('1'));
    assert.strictEqual(wasm.optional_i64_identity(wasm.optional_i64_neg_one()), BigInt('-1'));
    assert.strictEqual(wasm.optional_i64_identity(wasm.optional_i64_min()), BigInt('-9223372036854775808'));
    assert.strictEqual(wasm.optional_i64_identity(wasm.optional_i64_max()), BigInt('9223372036854775807'));

    assert.strictEqual(wasm.optional_u64_identity(wasm.optional_u64_none()), undefined);
    assert.strictEqual(wasm.optional_u64_identity(wasm.optional_u64_zero()), BigInt('0'));
    assert.strictEqual(wasm.optional_u64_identity(wasm.optional_u64_one()), BigInt('1'));
    assert.strictEqual(wasm.optional_u64_identity(wasm.optional_u64_min()), BigInt('0'));
    assert.strictEqual(wasm.optional_u64_identity(wasm.optional_u64_max()), BigInt('18446744073709551615'));

    assert.strictEqual(wasm.optional_i128_identity(wasm.optional_i128_none()), undefined);
    assert.strictEqual(wasm.optional_i128_identity(wasm.optional_i128_zero()), BigInt('0'));
    assert.strictEqual(wasm.optional_i128_identity(wasm.optional_i128_one()), BigInt('1'));
    assert.strictEqual(wasm.optional_i128_identity(wasm.optional_i128_neg_one()), BigInt('-1'));
    assert.strictEqual(wasm.optional_i128_identity(wasm.optional_i128_min()), -0x8000_0000_0000_0000_0000_0000_0000_0000n);
    assert.strictEqual(wasm.optional_i128_identity(wasm.optional_i128_max()), 0x7FFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFFn);
    assert.strictEqual(wasm.optional_i128_identity(0x3_1415_9265_3598_7932_3846n), 0x3_1415_9265_3598_7932_3846n);
    assert.strictEqual(wasm.optional_i128_identity(-0x3_1415_9265_3598_7932_3846n), -0x3_1415_9265_3598_7932_3846n);

    assert.strictEqual(wasm.optional_u128_identity(wasm.optional_u128_none()), undefined);
    assert.strictEqual(wasm.optional_u128_identity(wasm.optional_u128_zero()), BigInt('0'));
    assert.strictEqual(wasm.optional_u128_identity(wasm.optional_u128_one()), BigInt('1'));
    assert.strictEqual(wasm.optional_u128_identity(wasm.optional_u128_min()), BigInt('0'));
    assert.strictEqual(wasm.optional_u128_identity(wasm.optional_u128_max()), 0xFFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFFn);
    assert.strictEqual(wasm.optional_u128_identity(0x3_1415_9265_3598_7932_3846n), 0x3_1415_9265_3598_7932_3846n);

    assert.strictEqual(wasm.optional_bool_identity(wasm.optional_bool_none()), undefined);
    assert.strictEqual(wasm.optional_bool_identity(wasm.optional_bool_false()), false);
    assert.strictEqual(wasm.optional_bool_identity(wasm.optional_bool_true()), true);

    assert.strictEqual(wasm.optional_char_identity(wasm.optional_char_none()), undefined);
    assert.strictEqual(wasm.optional_char_identity(wasm.optional_char_letter()), 'a');
    assert.strictEqual(wasm.optional_char_identity(wasm.optional_char_face()), '😀');
};
