import { Shape, shapes } from './shapes.js';


/**
 * @param {StoredUnion} value
 * @returns {boolean}
 */
export function read(value) {
    const ret = wasm.read(value);
    return ret !== 0;
}

/**
 * @param {Sent} value
 * @returns {boolean}
 */
export function read_sent(value) {
    const ret = wasm.read_sent(value);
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
export function __wbg___wbindgen_is_object_8b968c3ab8e96595(arg0) {
    const val = arg0;
    const ret = typeof(val) === 'object' && val !== null;
    return ret;
}
export function __wbg___wbindgen_is_string_fc456fee5d3317de(arg0) {
    const ret = typeof(arg0) === 'string';
    return ret;
}
export function __wbg___wbindgen_is_symbol_f846131a047725ea(arg0) {
    const ret = typeof(arg0) === 'symbol';
    return ret;
}
export function __wbg___wbindgen_throw_4c88d8bf264fd984(arg0, arg1) {
    throw new Error(getStringFromWasm0(arg0, arg1));
}
export function __wbg_istypeof_AbortError_6ee439b33a5db819(arg0) {
    let result = false;
    try {
        result = arg0 instanceof DOMException && arg0.name === "AbortError";
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Elapsed_fb998b18cd0062bc(arg0) {
    let result = false;
    try {
        result = arg0 instanceof Temporal.Duration && arg0.sign === 1;
    } catch (_) {}
    if (!result) {
        try {
            result = arg0 instanceof Date;
        } catch (_) {}
    }
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Failed_f4e5a8b0699ce520(arg0) {
    let result = false;
    try {
        result = typeof arg0 === 'object' && arg0 !== null && arg0.kind === "fail";
    } catch (_) {}
    if (!result) {
        try {
            result = typeof arg0 === 'object' && arg0 !== null && arg0.kind === "fatal" && arg0.code === 1;
        } catch (_) {}
    }
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Kinds_a135018828983e62(arg0) {
    let result = false;
    try {
        result = typeof arg0 === 'object' && arg0 !== null && typeof arg0.a === 'string' && typeof arg0.b === 'number' && typeof arg0.c === 'boolean' && typeof arg0.d === 'bigint' && Array.isArray(arg0.e);
    } catch (_) {}
    if (!result) {
        try {
            result = typeof arg0 === 'object' && arg0 !== null && arg0.f instanceof Date && arg0.g instanceof Temporal.Instant && arg0.h instanceof String && arg0.i instanceof globalThis.string;
        } catch (_) {}
    }
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Literals_4af776a59f7d9856(arg0) {
    let result = false;
    try {
        result = typeof arg0 === 'object' && arg0 !== null && arg0.ratio === -1.5 && arg0.ready === true && arg0["last-error"] === null && "content-type" in arg0;
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Message_d532da8031958710(arg0) {
    let result = false;
    try {
        result = typeof arg0 === 'object' && arg0 !== null && arg0.role === "user" && Array.isArray(arg0.content) && "id" in arg0 && typeof arg0["content-type"] === 'string';
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Outlined_3c562a5847f98c9a(arg0) {
    let result = false;
    try {
        result = typeof arg0 === 'object' && arg0 !== null && arg0.outline instanceof Shape && arg0.inner instanceof shapes.Polygon;
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Polygon_7c2affe69d90cfc6(arg0) {
    let result = false;
    try {
        result = arg0 instanceof shapes.Polygon;
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Sent_Date_2e89882c440aa5bb(arg0) {
    let result = false;
    try {
        result = arg0 instanceof Date;
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Sent_Message_805c90d6f70d4bc9(arg0) {
    let result = false;
    try {
        result = typeof arg0 === 'object' && arg0 !== null && arg0.role === "user" && Array.isArray(arg0.content);
    } catch (_) {}
    if (!result) {
        try {
            result = typeof arg0 === 'object' && arg0 !== null && arg0.role === "system" && Array.isArray(arg0.content);
        } catch (_) {}
    }
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Square_e07eca0dbb50cb2f(arg0) {
    let result = false;
    try {
        result = arg0 instanceof Shape && arg0.sides === 4;
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_StoredBody_35d697f052e29d22(arg0) {
    let result = false;
    try {
        result = typeof arg0 === 'object' && arg0 !== null && "body" in arg0 && "bodyUsed" in arg0;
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
