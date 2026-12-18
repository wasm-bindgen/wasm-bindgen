import { Widget } from './a.js';
import { Widget as Widget2 } from './b.js';
import { shapes, default as _default, Shape } from './shapes.js';
import { Date as Date2 } from './snippets/import_is_type_of_reftest-8c288c2e0a1f6a81/inline0.js';


/**
 * @param {StoredUnion} value
 * @returns {boolean}
 */
export function read(value) {
    const ret = wasm.read(value);
    return ret !== 0;
}

/**
 * @param {PartA} value
 * @returns {boolean}
 */
export function read_part_a(value) {
    const ret = wasm.read_part_a(value);
    return ret !== 0;
}

/**
 * @param {PartB} value
 * @returns {boolean}
 */
export function read_part_b(value) {
    const ret = wasm.read_part_b(value);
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
export function __wbg___wbindgen_is_function_741ff2bb612836f5(arg0) {
    const ret = typeof(arg0) === 'function';
    return ret;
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
export function __wbg_istypeof_AbortError_4dc1e74dfd0d08b4_5ad940ac(arg0) {
    let result = false;
    try {
        result = arg0 instanceof DOMException && arg0.name === "AbortError";
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_AnyPolygon_6524df80794f2d8e_5ad940ac(arg0) {
    let result = false;
    try {
        result = arg0 instanceof shapes.Polygon;
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_AnyWidget_e39551ba67923d36_4579d50b(arg0) {
    let result = false;
    try {
        result = arg0 instanceof Widget;
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_AnyWidget_e39551ba67923d36_4679d69e(arg0) {
    let result = false;
    try {
        result = arg0 instanceof Widget2;
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_CanvasOrDate_554f2ac3c43acc31_5ad940ac(arg0) {
    let result = false;
    try {
        result = arg0 instanceof _default;
    } catch (_) {}
    if (!result) {
        try {
            result = arg0 instanceof Date && arg0.tagged === true;
        } catch (_) {}
    }
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Dated_b289f6fe90b68f02_5ad940ac(arg0) {
    let result = false;
    let property;
    try {
        result = typeof arg0 === 'object' && arg0 !== null && (property = arg0.outline, property instanceof Shape || property instanceof Date2);
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Elapsed_66133a32a95efb9b_5ad940ac(arg0) {
    let result = false;
    try {
        result = arg0 instanceof Temporal.Duration && arg0.sign === 1;
    } catch (_) {}
    if (!result) {
        try {
            result = arg0 instanceof lAudioContext;
        } catch (_) {}
    }
    if (!result) {
        try {
            result = arg0 instanceof Date;
        } catch (_) {}
    }
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Failed_dd62c09672e30640(arg0) {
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
export function __wbg_istypeof_Kinds_e952a612d35d247a_5ad940ac(arg0) {
    let result = false;
    try {
        result = typeof arg0 === 'object' && arg0 !== null && typeof arg0.a === 'string' && typeof arg0.b === 'number' && typeof arg0.c === 'boolean' && typeof arg0.d === 'bigint' && Array.isArray(arg0.e) && Array.isArray(arg0.f);
    } catch (_) {}
    if (!result) {
        try {
            result = typeof arg0 === 'object' && arg0 !== null && arg0.g instanceof Date && arg0.h instanceof Temporal.Duration && arg0.i instanceof lAudioContext && arg0.j instanceof Array;
        } catch (_) {}
    }
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Literals_c8d038de13f2da5f(arg0) {
    let result = false;
    try {
        result = typeof arg0 === 'object' && arg0 !== null && arg0.ratio === -1.5 && arg0.ready === true && arg0["last-error"] === null && "content-type" in arg0;
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Message_5a060a3c98271dbc(arg0) {
    let result = false;
    try {
        result = typeof arg0 === 'object' && arg0 !== null && arg0.role === "user" && Array.isArray(arg0.content) && "id" in arg0 && typeof arg0["content-type"] === 'string';
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Object_fc2527d4f4add2c4(arg0) {
    let result = false;
    try {
        result = typeof arg0 === 'object' && arg0 !== null;
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_OfWidget_33191381826ff27f_4579d50b(arg0) {
    let result = false;
    try {
        result = typeof arg0 === 'object' && arg0 !== null && arg0.part instanceof Widget;
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_OfWidget_33191381826ff27f_4679d69e(arg0) {
    let result = false;
    try {
        result = typeof arg0 === 'object' && arg0 !== null && arg0.part instanceof Widget2;
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Outlined_b845848d6d57b2bf_5ad940ac(arg0) {
    let result = false;
    let property;
    try {
        result = typeof arg0 === 'object' && arg0 !== null && arg0.outline instanceof Shape && (property = arg0.inner, property instanceof shapes.Polygon || property instanceof _default || property instanceof Date);
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Part_Widget_483b009f59ccd55b_4579d50b(arg0) {
    let result = false;
    try {
        result = arg0 instanceof Widget;
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Part_Widget_483b009f59ccd55b_4679d69e(arg0) {
    let result = false;
    try {
        result = arg0 instanceof Widget2;
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_PropertyContent_ee781f40c27b7ad1_5ad940ac(arg0) {
    let result = false;
    let property1;
    try {
        result = typeof arg0 === 'object' && arg0 !== null && (property1 = arg0.content, property1 instanceof property || typeof property1 === 'string');
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_PropertyKind_5961048e4ce06e0a_5ad940ac(arg0) {
    let result = false;
    let property1;
    try {
        result = arg0 instanceof property && (property1 = arg0.kind, property1 === "a" || property1 === "b");
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Role_752416ac325c0bfa(arg0) {
    let result = false;
    let property;
    try {
        result = typeof arg0 === 'object' && arg0 !== null && (property = arg0.role, property === "user" || property === "system" || property === "developer") && (property = arg0.code, property === 1 || property === "1" || property === null);
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Sent_Date_10314c0601d9a4bc_5ad940ac(arg0) {
    let result = false;
    let property;
    try {
        result = arg0 instanceof Date;
    } catch (_) {}
    if (!result) {
        try {
            result = typeof arg0 === 'object' && arg0 !== null && (property = arg0.at, property instanceof Date || property instanceof Date2);
        } catch (_) {}
    }
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Sent_Figure_d1d8de65c1b9ba57_5ad940ac(arg0) {
    let result = false;
    let property;
    try {
        result = arg0 instanceof Shape && arg0.sides === 4;
    } catch (_) {}
    if (!result) {
        try {
            result = typeof arg0 === 'object' && arg0 !== null && (property = arg0.outline, property instanceof Shape || property instanceof Widget);
        } catch (_) {}
    }
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Sent_Message_c5098aa82032b37c(arg0) {
    let result = false;
    let property;
    try {
        result = typeof arg0 === 'object' && arg0 !== null && (property = arg0.role, property === "user" || property === "system") && Array.isArray(arg0.content);
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Shorthand_2dc0c1dea8547a04(arg0) {
    let result = false;
    try {
        result = typeof arg0 === 'object' && arg0 !== null && "body" in arg0 && "content-type" in arg0 && arg0.kind === "ok";
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Square_87fd55126977d489_5ad940ac(arg0) {
    let result = false;
    try {
        result = arg0 instanceof Shape && arg0.sides === 4;
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_StoredBody_208a5eeef0f77191(arg0) {
    let result = false;
    try {
        result = typeof arg0 === 'object' && arg0 !== null && "body" in arg0 && "bodyUsed" in arg0;
    } catch (_) {}
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Triangle_ef44b8affc9d5923_5ad940ac(arg0) {
    let result = false;
    try {
        result = arg0 instanceof Shape && arg0.sides === 3;
    } catch (_) {}
    if (!result) {
        try {
            result = arg0 instanceof Date2;
        } catch (_) {}
    }
    const ret = result;
    return ret;
}
export function __wbg_istypeof_Unions_5c61693afa15f430_5ad940ac(arg0) {
    let result = false;
    let property;
    try {
        result = typeof arg0 === 'object' && arg0 !== null && (property = arg0.content, typeof property === 'string' || Array.isArray(property)) && (property = arg0.at, property === "now" || typeof property === 'number' || property === null || property instanceof Temporal.Duration);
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
const lAudioContext = (typeof AudioContext !== 'undefined' ? AudioContext : (typeof webkitAudioContext !== 'undefined' ? webkitAudioContext : undefined));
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
