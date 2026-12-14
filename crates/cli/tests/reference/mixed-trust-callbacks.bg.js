import { call_untrusted_a, call_untrusted_b } from 'untrusted';


export function mixed_trust() {
    wasm.mixed_trust();
}
export function __wbg___wbindgen_throw_4c88d8bf264fd984(arg0, arg1) {
    throw new Error(getStringFromWasm0(arg0, arg1));
}
export function __wbg_call_trusted_de6715135b23adf0(arg0, arg1) {
    try {
        var state0 = {a: arg0, b: arg1};
        var cb0 = (arg0) => wasm_bindgen_0000000000000000___convert__closures_____invoke___u32______true__2(state0.a, state0.b, arg0);
        call_trusted(cb0);
    } finally {
        state0.a = 0;
    }
}
export function __wbg_call_untrusted_a_d2e548c598bc8642(arg0, arg1) {
    try {
        var state0 = {a: arg0, b: arg1};
        var cb0 = (arg0) => wasm_bindgen_0000000000000000___convert__closures_____invoke___u32______true_(state0.a, state0.b, arg0);
        call_untrusted_a(cb0);
    } finally {
        state0.a = 0;
    }
}
export function __wbg_call_untrusted_b_9d3dfd7582db85d9(arg0, arg1) {
    try {
        var state0 = {a: arg0, b: arg1};
        var cb0 = (arg0) => wasm_bindgen_0000000000000000___convert__closures_____invoke___u32______true_(state0.a, state0.b, arg0);
        call_untrusted_b(cb0);
    } finally {
        state0.a = 0;
    }
}
export function __wbindgen_init_externref_table() {
    const table = wasm.__wbindgen_externrefs;
    table.set(0, undefined);
    table.set(1024, undefined);
    table.set(1025, null);
    table.set(1026, true);
    table.set(1027, false);
}
function wasm_bindgen_0000000000000000___convert__closures_____invoke___u32______true_(arg0, arg1, arg2) {
    wasm.wasm_bindgen_0000000000000000___convert__closures_____invoke___u32______true_(arg0, arg1, arg2);
}

function wasm_bindgen_0000000000000000___convert__closures_____invoke___u32______true__2(arg0, arg1, arg2) {
    wasm.wasm_bindgen_0000000000000000___convert__closures_____invoke___u32______true__2(arg0, arg1, arg2);
}

function getStringFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return decodeText(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}

let cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

let cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
cachedTextDecoder.decode();
const MAX_SAFARI_DECODE_BYTES = 2146435072;
let numBytesDecoded = 0;
function decodeText(bytes) {
    numBytesDecoded += bytes.length;
    if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
        cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
        cachedTextDecoder.decode();
        numBytesDecoded = bytes.length;
    }
    return cachedTextDecoder.decode(bytes);
}


let wasm;
export function __wbg_set_wasm(val) {
    wasm = val;
}
