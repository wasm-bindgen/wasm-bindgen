/**
 * @enum {0 | 1 | 2}
 */
export const Color = Object.freeze({
    Red: 0, "0": "Red",
    Green: 1, "1": "Green",
    Blue: 2, "2": "Blue",
});

export class Rectangle {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        RectangleFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_rectangle_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    get height() {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        const ret = wasm.__wbg_get_rectangle_height(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get width() {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        const ret = wasm.__wbg_get_rectangle_width(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} arg0
     */
    set height(arg0) {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        wasm.__wbg_set_rectangle_height(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set width(arg0) {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        wasm.__wbg_set_rectangle_width(this.__wbg_ptr, arg0);
    }
}
if (Symbol.dispose) Rectangle.prototype[Symbol.dispose] = Rectangle.prototype.free;

class default__Counter {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        default__CounterFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_default__counter_free(ptr, 0);
    }
    increment() {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        wasm.default__counter_increment(this.__wbg_ptr);
    }
    /**
     * @param {number} initial
     */
    constructor(initial) {
        const ret = wasm.default__counter_new(initial);
        this.__wbg_ptr = ret;
        default__CounterFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @param {number} val
     */
    set value(val) {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        wasm.default__counter_set_value(this.__wbg_ptr, val);
    }
    /**
     * @returns {number}
     */
    get value() {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        const ret = wasm.default__counter_value(this.__wbg_ptr);
        return ret;
    }
}
if (Symbol.dispose) default__Counter.prototype[Symbol.dispose] = default__Counter.prototype.free;

/**
 * @param {string} a
 * @param {string} b
 * @returns {string}
 */
function default__concat(a, b) {
    let deferred3_0;
    let deferred3_1;
    try {
        let ptr0, len0, ptr1, len1;
        try {
            ptr0 = passStringToWasm0(a, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len0 = WASM_VECTOR_LEN;
            ptr1 = passStringToWasm0(b, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len1 = WASM_VECTOR_LEN;
        } catch (e) {
            if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
            if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
            throw e;
        }
        const ret = wasm.default__concat(ptr0, len0, ptr1, len1);
        deferred3_0 = ret[0];
        deferred3_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred3_0, deferred3_1, 1);
    }
}

/**
 * @param {string} s
 * @returns {string}
 */
function default__uppercase__uppercase(s) {
    let deferred2_0;
    let deferred2_1;
    try {
        const ptr0 = passStringToWasm0(s, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.default__uppercase__uppercase(ptr0, len0);
        deferred2_0 = ret[0];
        deferred2_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
    }
}

const _default = {};
_default.Counter = default__Counter;
_default.concat = default__concat;
_default.uppercase = {};
_default.uppercase.uppercase = default__uppercase__uppercase;
export { _default as default }

/**
 * @param {number} a
 * @param {number} b
 * @returns {number}
 */
function math__add(a, b) {
    const ret = wasm.math__add(a, b);
    return ret;
}

/**
 * @param {number} a
 * @param {number} b
 * @returns {number}
 */
function math__divide(a, b) {
    const ret = wasm.math__divide(a, b);
    return ret;
}

/**
 * @param {number} a
 * @param {number} b
 * @returns {number}
 */
function math__multiply(a, b) {
    const ret = wasm.math__multiply(a, b);
    return ret;
}

export const math = {};
math.add = math__add;
math.divide = math__divide;
math.multiply = math__multiply;

class models__3d__Point3D {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        models__3d__Point3DFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_models__3d__point3d_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    get x() {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        const ret = wasm.__wbg_get_models__3d__point3d_x(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get y() {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        const ret = wasm.__wbg_get_models__3d__point3d_y(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get z() {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        const ret = wasm.__wbg_get_models__3d__point3d_z(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} arg0
     */
    set x(arg0) {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        wasm.__wbg_set_models__3d__point3d_x(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set y(arg0) {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        wasm.__wbg_set_models__3d__point3d_y(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set z(arg0) {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        wasm.__wbg_set_models__3d__point3d_z(this.__wbg_ptr, arg0);
    }
}
if (Symbol.dispose) models__3d__Point3D.prototype[Symbol.dispose] = models__3d__Point3D.prototype.free;

class models__Point {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        models__PointFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_models__point_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    get x() {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        const ret = wasm.__wbg_get_models__point_x(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get y() {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        const ret = wasm.__wbg_get_models__point_y(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} arg0
     */
    set x(arg0) {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        wasm.__wbg_set_models__point_x(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set y(arg0) {
        if (this.__wbg_ptr == 0) throw new TypeError('Attempt to use a moved value');
        wasm.__wbg_set_models__point_y(this.__wbg_ptr, arg0);
    }
}
if (Symbol.dispose) models__Point.prototype[Symbol.dispose] = models__Point.prototype.free;

export const models = {};
models['3d'] = {};
models['3d'].Point3D = models__3d__Point3D;
models.Point = models__Point;

/**
 * @returns {number}
 */
export function regular_function() {
    const ret = wasm.regular_function();
    return ret;
}

/**
 * @enum {0 | 1 | 2}
 */
const types__Status = Object.freeze({
    Pending: 0, "0": "Pending",
    Active: 1, "1": "Active",
    Complete: 2, "2": "Complete",
});

/**
 * @enum {200 | 404 | 500}
 */
const types__http__HttpStatus = Object.freeze({
    Ok: 200, "200": "Ok",
    NotFound: 404, "404": "NotFound",
    ServerError: 500, "500": "ServerError",
});

export const types = {};
types.Status = types__Status;
types.http = {};
types.http.HttpStatus = types__http__HttpStatus;

/**
 * @param {string} s
 * @returns {string}
 */
function utils__string__uppercase(s) {
    let deferred2_0;
    let deferred2_1;
    try {
        const ptr0 = passStringToWasm0(s, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.utils__string__uppercase(ptr0, len0);
        deferred2_0 = ret[0];
        deferred2_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
    }
}

export const utils = {};
utils.string = {};
utils.string.uppercase = utils__string__uppercase;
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
const RectangleFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_rectangle_free(ptr, 1));
const default__CounterFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_default__counter_free(ptr, 1));
const models__3d__Point3DFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_models__3d__point3d_free(ptr, 1));
const models__PointFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_models__point_free(ptr, 1));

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

function passStringToWasm0(arg, malloc, realloc) {
    if (realloc === undefined) {
        const buf = cachedTextEncoder.encode(arg);
        const ptr = malloc(buf.length, 1) >>> 0;
        getUint8ArrayMemory0().subarray(ptr, ptr + buf.length).set(buf);
        WASM_VECTOR_LEN = buf.length;
        return ptr;
    }

    let len = arg.length;
    let ptr = malloc(len, 1) >>> 0;

    const mem = getUint8ArrayMemory0();

    let offset = 0;

    for (; offset < len; offset++) {
        const code = arg.charCodeAt(offset);
        if (code > 0x7F) break;
        mem[ptr + offset] = code;
    }
    if (offset !== len) {
        if (offset !== 0) {
            arg = arg.slice(offset);
        }
        ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;
        const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);
        const ret = cachedTextEncoder.encodeInto(arg, view);

        offset += ret.written;
        ptr = realloc(ptr, len, offset, 1) >>> 0;
    }

    WASM_VECTOR_LEN = offset;
    return ptr;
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

const cachedTextEncoder = new TextEncoder();

if (!('encodeInto' in cachedTextEncoder)) {
    cachedTextEncoder.encodeInto = function (arg, view) {
        const buf = cachedTextEncoder.encode(arg);
        view.set(buf);
        return {
            read: arg.length,
            written: buf.length
        };
    };
}

let WASM_VECTOR_LEN = 0;


let wasm;
export function __wbg_set_wasm(val) {
    wasm = val;
}
