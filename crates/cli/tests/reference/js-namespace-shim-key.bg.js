export function exported() {
    wasm.exported();
}
export function __wbg___wbindgen_throw_4c88d8bf264fd984(arg0, arg1) {
    throw new Error(getStringFromWasm0(arg0, arg1));
}
export function __wbg_c_27eb6c8c34a36e09(arg0, arg1) {
    a.c(getStringFromWasm0(arg0, arg1));
}
export function __wbg_c_62f7c495c0da1f6c(arg0, arg1) {
    a.b.c(getStringFromWasm0(arg0, arg1));
}
export function __wbg_info_219b4a73877b158f(arg0, arg1) {
    epsilon.info(getStringFromWasm0(arg0, arg1));
}
export function __wbg_info_b8c8b37229b5e91d(arg0, arg1) {
    delta.info(getStringFromWasm0(arg0, arg1));
}
export function __wbg_log_aa9c51e79de6434e(arg0, arg1) {
    alpha.log(getStringFromWasm0(arg0, arg1));
}
export function __wbg_log_df735e8b40a03464(arg0, arg1) {
    beta.log(getStringFromWasm0(arg0, arg1));
}
export function __wbg_static_accessor_STATE_21acaf98a2b6b7ca() {
    const ret = iota.STATE;
    return ret;
}
export function __wbg_static_accessor_STATE_73563c4d96c22122() {
    const ret = theta.STATE;
    return ret;
}
export function __wbg_warn_505bf06fa20f48dc(arg0, arg1) {
    warn(getStringFromWasm0(arg0, arg1));
}
export function __wbg_warn_74a4944fa727b481(arg0, arg1) {
    gamma.warn(getStringFromWasm0(arg0, arg1));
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
