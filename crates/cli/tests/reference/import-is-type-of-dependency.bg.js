import { Token } from './snippets/is-type-of-inline-00e3cd9dcf86d4af/inline0.js';
import { Shape } from './snippets/is-type-of-local-b6c0e358806cbfd9/js/shapes.js';
import { Label } from './snippets/is-type-of-member-23e32140876527b1/inline0.js';
import { Frame } from './snippets/is-type-of-variant-c23390d6575480e4/js/frames.js';


/**
 * @param {Drawn} value
 * @returns {boolean}
 */
export function read(value) {
    const ret = wasm.read(value);
    return ret !== 0;
}

/**
 * @param {any} value
 * @returns {number}
 */
export function test(value) {
    const ret = wasm.test(value);
    return ret >>> 0;
}
export function __wbg___wbindgen_throw_4c88d8bf264fd984(arg0, arg1) {
    throw new Error(getStringFromWasm0(arg0, arg1));
}
export function __wbg_istypeof_AnyToken_27c236d04137b5da_cee6f1bc(arg0) {
    let result = false;
    try {
        result = arg0 instanceof Token;
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Drawn_Frame_bdb7d67e2a0fd6ad_cee6f1bc(arg0) {
    let result = false;
    try {
        result = arg0 instanceof Frame;
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Labelled_a2e10c9dc8c61675_cee6f1bc(arg0) {
    let result = false;
    let property;
    try {
        result = typeof arg0 === 'object' && arg0 !== null && (property = arg0.label, property instanceof Label || typeof property === 'string');
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Square_fdcd2fb8630bd8db_cee6f1bc(arg0) {
    let result = false;
    try {
        result = arg0 instanceof Shape && arg0.sides === 4;
    } catch (_) {}
    const ret = result;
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
