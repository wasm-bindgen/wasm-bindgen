export function exported() {
    wasm.exported();
}
export function __wbg___wbindgen_throw_4c88d8bf264fd984(arg0, arg1) {
    throw new Error(getStringFromWasm0(arg0, arg1));
}
export function __wbg_static_accessor_NAMESPACE_OPTIONAL_b9bf8f551b93cb41() {
    const ret = (o => o == null ? undefined : o.NAMESPACE_OPTIONAL)(typeof test === 'undefined' ? undefined : test);
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}
export function __wbg_static_accessor_NAMESPACE_PLAIN_a008a31c5522d406() {
    const ret = test.NAMESPACE_PLAIN;
    return ret;
}
export function __wbg_static_accessor_NESTED_NAMESPACE_OPTIONAL_95bd855aa229802c() {
    const ret = (o => o == null ? undefined : o.NESTED_NAMESPACE_OPTIONAL)((o => o == null ? undefined : o.test2)(typeof test1 === 'undefined' ? undefined : test1));
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}
export function __wbg_static_accessor_NESTED_NAMESPACE_PLAIN_96275dd6d61a36d2() {
    const ret = test1.test2.NESTED_NAMESPACE_PLAIN;
    return ret;
}
export function __wbg_static_accessor_NULLABLE_d9f5621bb87ec6bc() {
    const ret = NULLABLE;
    return ret === null ? 1025 : addToExternrefTable0(ret);
}
export function __wbg_static_accessor_OPTIONAL_8c4485fd717985fd() {
    const ret = typeof OPTIONAL === 'undefined' ? undefined : OPTIONAL;
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}
export function __wbg_static_accessor_OPTIONAL_NULLABLE_49d06ca9b65c376f() {
    const ret = typeof OPTIONAL_NULLABLE === 'undefined' ? undefined : OPTIONAL_NULLABLE;
    return ret === undefined ? 0 : ret === null ? 1025 : addToExternrefTable0(ret);
}
export function __wbg_static_accessor_PLAIN_c0ea7240f2fd9157() {
    const ret = PLAIN;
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
function addToExternrefTable0(obj) {
    const idx = wasm.__externref_table_alloc();
    wasm.__wbindgen_externrefs.set(idx, obj);
    return idx;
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
