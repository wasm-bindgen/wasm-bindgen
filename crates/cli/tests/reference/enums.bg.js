/**
 * A color.
 * @enum {0 | 1 | 2}
 */
export const Color = Object.freeze({
    /**
     * Green as a leaf.
     */
    Green: 0, "0": "Green",
    /**
     * Yellow as the sun.
     */
    Yellow: 1, "1": "Yellow",
    /**
     * Red as a rose.
     */
    Red: 2, "2": "Red",
});

/**
 * @enum {0 | 1 | 42 | 43}
 */
export const ImplicitDiscriminant = Object.freeze({
    A: 0, "0": "A",
    B: 1, "1": "B",
    C: 42, "42": "C",
    D: 43, "43": "D",
});

/**
 * A C-style enum with negative discriminants.
 * @enum {-1 | 0 | 1}
 */
export const Ordering = Object.freeze({
    Less: -1, "-1": "Less",
    Equal: 0, "0": "Equal",
    Greater: 1, "1": "Greater",
});

/**
 * @param {Color} color
 * @returns {Color}
 */
export function enum_echo(color) {
    const ret = wasm.enum_echo(color);
    return ret;
}

/**
 * @param {Color} color
 * @returns {ColorName}
 */
export function get_name(color) {
    const ret = wasm.get_name(color);
    return __wbindgen_enum_ColorName[ret];
}

/**
 * @param {Color | null} [color]
 * @returns {Color | undefined}
 */
export function option_enum_echo(color) {
    const ret = wasm.option_enum_echo(isLikeNone(color) ? 3 : color);
    return ret === 3 ? undefined : ret;
}

/**
 * @param {Ordering | null} [order]
 * @returns {Ordering | undefined}
 */
export function option_order(order) {
    const ret = wasm.option_order(isLikeNone(order) ? 2 : order);
    return ret === 2 ? undefined : ret;
}

/**
 * @param {ColorName | null} [color]
 * @returns {ColorName | undefined}
 */
export function option_string_enum_echo(color) {
    const ret = wasm.option_string_enum_echo(isLikeNone(color) ? 4 : ((__wbindgen_enum_ColorName.indexOf(color) + 1 || 4) - 1));
    return __wbindgen_enum_ColorName[ret];
}
export function __wbg___wbindgen_throw_4c88d8bf264fd984(arg0, arg1) {
    throw new Error(getStringFromWasm0(arg0, arg1));
}
export function __wbindgen_init_externref_table() {
    const table = wasm.__wbindgen_externrefs;
    table.set(0, undefined);
    table.set(1024, undefined);
    table.set(1025, null);
    table.set(1026, true);
    table.set(1027, false);
}
const __wbindgen_enum_ColorName = ["green", "yellow", "red"];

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

function isLikeNone(x) {
    return x === undefined || x === null;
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
