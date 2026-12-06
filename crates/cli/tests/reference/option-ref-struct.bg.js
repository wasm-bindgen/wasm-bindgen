export class Opt {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        OptFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_opt_free(ptr, 0);
    }
    /**
     * @param {Opt | null} [other]
     * @returns {number}
     */
    sum(other) {
        if (!isLikeNone(other)) {
            _assertClass(other, Opt);
        }
        const ret = wasm.opt_sum(this.__wbg_ptr, isLikeNone(other) ? 2 : other.__wbg_ptr);
        return ret >>> 0;
    }
}
if (Symbol.dispose) Opt.prototype[Symbol.dispose] = Opt.prototype.free;

/**
 * @param {Opt | null} [value]
 * @returns {boolean}
 */
export function nullable_option_ref(value) {
    if (!isLikeNone(value)) {
        _assertClass(value, Opt);
    }
    const ret = wasm.nullable_option_ref(value === undefined ? 2 : value === null ? 1 : value.__wbg_ptr);
    return ret !== 0;
}

/**
 * @param {Opt | null} value
 * @returns {number | null}
 */
export function nullable_ref(value) {
    if (value !== null) {
        _assertClass(value, Opt);
    }
    const ret = wasm.nullable_ref(value === null ? 1 : value.__wbg_ptr);
    return ret === Number.MAX_SAFE_INTEGER - 1 ? null : ret;
}

/**
 * @param {Opt | null} [value]
 * @returns {number | undefined}
 */
export function optional_ref(value) {
    if (!isLikeNone(value)) {
        _assertClass(value, Opt);
    }
    const ret = wasm.optional_ref(isLikeNone(value) ? 2 : value.__wbg_ptr);
    return ret === Number.MAX_SAFE_INTEGER ? undefined : ret;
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
const OptFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_opt_free(ptr, 1));

function _assertClass(instance, klass) {
    if (!(instance instanceof klass)) {
        throw new Error(`expected instance of ${klass.name}`);
    }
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
