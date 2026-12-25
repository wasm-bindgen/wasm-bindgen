export class SomeStruct {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        SomeStructFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_somestruct_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    get someField() {
        const ret = wasm.__wbg_get_somestruct_someField(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {number} arg0
     */
    set someField(arg0) {
        wasm.__wbg_set_somestruct_someField(this.__wbg_ptr, arg0);
    }
    /**
     * @returns {number}
     */
    get computedValue() {
        const ret = wasm.somestruct_computedValue(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {number} initialValue
     */
    constructor(initialValue) {
        const ret = wasm.somestruct_new(initialValue);
        this.__wbg_ptr = ret;
        SomeStructFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @param {number} newValue
     */
    set computedValue(newValue) {
        wasm.somestruct_set_computedValue(this.__wbg_ptr, newValue);
    }
    /**
     * @param {any} importedClass
     * @param {number | null} [optionalArg] - a converted name
     */
    someMethod(importedClass, optionalArg) {
        wasm.somestruct_someMethod(this.__wbg_ptr, importedClass, isLikeNone(optionalArg) ? Number.MAX_SAFE_INTEGER : (optionalArg) >>> 0);
    }
}
if (Symbol.dispose) SomeStruct.prototype[Symbol.dispose] = SomeStruct.prototype.free;

/**
 * The name is explicit, the parameters are converted.
 * @param {number} someArg
 * @param {number} explicit_arg
 */
export function explicit_name(someArg, explicit_arg) {
    wasm.explicit_name(someArg, explicit_arg);
}

/**
 * @param {number} someArg
 * @param {number} _unusedArg
 * @param {number} arg2d
 */
export function exportedFunction(someArg, _unusedArg, arg2d) {
    wasm.exportedFunction(someArg, _unusedArg, arg2d);
}
export function __wbg___wbindgen_throw_4c88d8bf264fd984(arg0, arg1) {
    throw new Error(getStringFromWasm0(arg0, arg1));
}
export function __wbg_importedFunction_0f8a145a3bed49f4(arg0) {
    importedFunction(arg0 >>> 0);
}
export function __wbg_not__snake_case_f1f5cf6d21e05864() {
    not__snake_case();
}
export function __wbg_set_someProp_50726273c4e00a8e(arg0, arg1) {
    arg0.someProp = arg1 >>> 0;
}
export function __wbg_someMethod_86435e6c7e254376(arg0) {
    arg0.someMethod();
}
export function __wbg_someProp_75809cdf12b8d203(arg0) {
    const ret = arg0.someProp;
    return ret;
}
export function __wbg_to2dArray_2373251b4787d9ee() {
    to2dArray();
}
export function __wbindgen_init_externref_table() {
    const table = wasm.__wbindgen_externrefs;
    table.set(0, undefined);
    table.set(1024, undefined);
    table.set(1025, null);
    table.set(1026, true);
    table.set(1027, false);
}
const SomeStructFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_somestruct_free(ptr, 1));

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
