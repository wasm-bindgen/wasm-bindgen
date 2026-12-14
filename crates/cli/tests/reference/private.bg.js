/**
 * A hidden enum that is not exported
 * @enum {0 | 1}
 */
const HiddenEnum = Object.freeze({
    Variant1: 0, "0": "Variant1",
    Variant2: 1, "1": "Variant2",
});

/**
 * A hidden struct that is not exported but can be used as an argument type
 */
class HiddenStruct {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        HiddenStructFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_hiddenstruct_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    get value() {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        const ret = wasm.__wbg_get_hiddenstruct_value(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} arg0
     */
    set value(arg0) {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        wasm.__wbg_set_hiddenstruct_value(this.__wbg_ptr, arg0);
    }
}
if (Symbol.dispose) HiddenStruct.prototype[Symbol.dispose] = HiddenStruct.prototype.free;

/**
 * A public enum that is exported
 * @enum {0 | 1}
 */
export const PublicEnum = Object.freeze({
    A: 0, "0": "A",
    B: 1, "1": "B",
});

/**
 * A public struct that is exported
 */
export class PublicStruct {
    static __wrap(ptr) {
        const obj = Object.create(PublicStruct.prototype);
        obj.__wbg_ptr = ptr;
        PublicStructFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        PublicStructFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_publicstruct_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    get value() {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        const ret = wasm.__wbg_get_publicstruct_value(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} arg0
     */
    set value(arg0) {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        wasm.__wbg_set_publicstruct_value(this.__wbg_ptr, arg0);
    }
}
if (Symbol.dispose) PublicStruct.prototype[Symbol.dispose] = PublicStruct.prototype.free;

/**
 * Function that returns a public struct
 * @returns {PublicStruct}
 */
export function get_public_struct() {
    const ret = wasm.get_public_struct();
    return PublicStruct.__wrap(ret);
}

class internal__NamespacedHidden {
    static __wrap(ptr) {
        const obj = Object.create(internal__NamespacedHidden.prototype);
        obj.__wbg_ptr = ptr;
        internal__NamespacedHiddenFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        internal__NamespacedHiddenFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_internal__namespacedhidden_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    get data() {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        const ret = wasm.__wbg_get_internal__namespacedhidden_data(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} arg0
     */
    set data(arg0) {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        wasm.__wbg_set_internal__namespacedhidden_data(this.__wbg_ptr, arg0);
    }
}
if (Symbol.dispose) internal__NamespacedHidden.prototype[Symbol.dispose] = internal__NamespacedHidden.prototype.free;

/**
 * @returns {internal__NamespacedHidden}
 */
function internal__create_namespaced() {
    const ret = wasm.internal__create_namespaced();
    return internal__NamespacedHidden.__wrap(ret);
}

export const internal = {};
internal.NamespacedHidden = internal__NamespacedHidden;
internal.create_namespaced = internal__create_namespaced;

/**
 * Function that takes a hidden enum as an argument
 * @param {HiddenEnum} hidden
 * @returns {number}
 */
export function use_hidden_enum(hidden) {
    const ret = wasm.use_hidden_enum(hidden);
    return ret;
}

/**
 * Function that takes a hidden struct as an argument
 * @param {HiddenStruct} hidden
 * @returns {number}
 */
export function use_hidden_struct(hidden) {
    _assertClass(hidden, HiddenStruct);
    if (hidden.__wbg_ptr === 0) {
        throw new TypeError('Attempt to use a moved value');
    }
    var ptr0 = hidden.__destroy_into_raw();
    const ret = wasm.use_hidden_struct(ptr0);
    return ret;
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
const HiddenStructFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_hiddenstruct_free(ptr, 1));
const PublicStructFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_publicstruct_free(ptr, 1));
const internal__NamespacedHiddenFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_internal__namespacedhidden_free(ptr, 1));

function _assertClass(instance, klass) {
    if (!(instance instanceof klass)) {
        throw new TypeError(`expected instance of ${klass.name}`);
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
