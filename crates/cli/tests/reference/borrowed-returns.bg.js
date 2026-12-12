export class Store {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        StoreFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_store_free(ptr, 0);
    }
    /**
     * @returns {Uint8Array}
     */
    bytes() {
        const ret = wasm.store_bytes(this.__wbg_ptr);
        return getArrayU8FromWasm0(ret[0], ret[1]).slice();
    }
    /**
     * @returns {Float64Array}
     */
    floats() {
        const ret = wasm.store_floats(this.__wbg_ptr);
        return getArrayF64FromWasm0(ret[0], ret[1]).slice();
    }
    /**
     * @returns {string[]}
     */
    strs() {
        const ret = wasm.store_strs(this.__wbg_ptr);
        const v1 = [];
        let p1 = ret[0];
        p1 = p1 >>> 0;
        const view1 = getDataViewMemory0();
        for (const end1 = p1 + ret[1] * 8; p1 < end1; p1 += 8) {
            v1.push(getStringFromWasm0(view1.getInt32(p1 + 0, true), view1.getInt32(p1 + 4, true)));
        }
        wasm.__wbindgen_free(ret[0], ret[1] * 8, 4);
        return v1;
    }
    /**
     * @returns {string}
     */
    text() {
        const ret = wasm.store_text(this.__wbg_ptr);
        return getStringFromWasm0(ret[0], ret[1]);
    }
    /**
     * @returns {any[]}
     */
    values() {
        const ret = wasm.store_values(this.__wbg_ptr);
        return getArrayJsValueViewFromWasm0(ret[0], ret[1]);
    }
}
if (Symbol.dispose) Store.prototype[Symbol.dispose] = Store.prototype.free;

/**
 * @returns {Uint8Array | undefined}
 */
export function leaked_mut() {
    const ret = wasm.leaked_mut();
    return ret[0] === 0 ? undefined : getArrayU8FromWasm0(ret[0], ret[1]);
}

/**
 * @returns {Uint8Array | undefined}
 */
export function static_option() {
    const ret = wasm.static_option();
    return ret[0] === 0 ? undefined : getArrayU8FromWasm0(ret[0], ret[1]);
}

/**
 * @returns {Uint8Array}
 */
export function static_result() {
    const ret = wasm.static_result();
    if (ret[3]) {
        throw takeFromExternrefTable0(ret[2]);
    }
    return getArrayU8FromWasm0(ret[0], ret[1]);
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
const StoreFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_store_free(ptr, 1));

function getArrayF64FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getFloat64ArrayMemory0().subarray(ptr / 8, ptr / 8 + len);
}

function getArrayJsValueViewFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    const mem = getDataViewMemory0();
    const result = [];
    for (let i = ptr; i < ptr + 4 * len; i += 4) {
        result.push(wasm.__wbindgen_externrefs.get(mem.getUint32(i, true)));
    }
    return result;
}

function getArrayU8FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint8ArrayMemory0().subarray(ptr / 1, ptr / 1 + len);
}

let cachedDataViewMemory0 = null;
function getDataViewMemory0() {
    if (cachedDataViewMemory0 === null || cachedDataViewMemory0.buffer.detached === true || (cachedDataViewMemory0.buffer.detached === undefined && cachedDataViewMemory0.buffer !== wasm.memory.buffer)) {
        cachedDataViewMemory0 = new DataView(wasm.memory.buffer);
    }
    return cachedDataViewMemory0;
}

let cachedFloat64ArrayMemory0 = null;
function getFloat64ArrayMemory0() {
    if (cachedFloat64ArrayMemory0 === null || cachedFloat64ArrayMemory0.byteLength === 0) {
        cachedFloat64ArrayMemory0 = new Float64Array(wasm.memory.buffer);
    }
    return cachedFloat64ArrayMemory0;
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

function takeFromExternrefTable0(idx) {
    const value = wasm.__wbindgen_externrefs.get(idx);
    wasm.__externref_table_dealloc(idx);
    return value;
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
