export function _function() {
    wasm._function();
}

export function _var() {
    wasm._var();
}

export function exported() {
    wasm.exported();
}

/**
 * @param {number} _new
 * @param {number} _var
 * @param {number} _switch
 * @param {number} _default
 * @param {number} _arguments
 */
export function weird_arguments(_new, _var, _switch, _default, _arguments) {
    wasm.weird_arguments(_new, _var, _switch, _default, _arguments);
}
export function __wbg___wbindgen_throw_a69a1cfc42edeaa0(arg0, arg1) {
    throw new Error(getStringFromWasm0(arg0, arg1));
}
export function __wbg_await_4ea226770dbb5814() {
    await();
}
export function __wbg_let_bd65bc5e4baee9c0(arg0) {
    arg0.let();
}
export function __wbg_new_0b4adac5ab454784() {
    const ret = window.__TAURI__.menu.Menu.new();
    return ret;
}
export function __wbg_new_2f43e23298be9748() {
    B.new();
}
export function __wbg_new_362ab92ad95939a2() {
    const ret = A.new();
    return ret;
}
export function __wbg_static_accessor_TRUE_c4e736fa46a2ab00() {
    const ret = true;
    return ret;
}
export function __wbindgen_init_externref_table() {
    const table = wasm.__wbindgen_externrefs;
    table.set(0, undefined);
    table.set(1024, undefined);
    table.set(1025, null);
    table.set(1026, true);
    table.set(1027, false);
}
function getStringFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    if (len <= 12) {
        const mem = getUint8ArrayMemory0();
        const end = ptr + len;
        let str = '';
        let i = ptr;
        for (; i + 4 <= end; i += 4) {
            const a = mem[i], b = mem[i + 1], c = mem[i + 2], d = mem[i + 3];
            if ((a | b | c | d) > 0x7F) break;
            str += String.fromCharCode(a, b, c, d);
        }
        for (; i < end; i++) {
            if (mem[i] > 0x7F) break;
            str += String.fromCharCode(mem[i]);
        }
        if (i === end) return str;
    }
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
