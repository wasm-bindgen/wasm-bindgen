export class Options {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        OptionsFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_options_free(ptr, 0);
    }
    /**
     * @returns {DigitsKind | undefined}
     */
    get digits() {
        const ret = wasm.__wbg_get_options_digits(this.__wbg_ptr);
        return __wbindgen_enum_DigitsKind[ret];
    }
    /**
     * @returns {ModeKind}
     */
    get mode() {
        const ret = wasm.__wbg_get_options_mode(this.__wbg_ptr);
        return __wbindgen_enum_ModeKind[ret];
    }
    /**
     * @param {DigitsKind | null} [arg0]
     */
    set digits(arg0) {
        wasm.__wbg_set_options_digits(this.__wbg_ptr, isLikeNone(arg0) ? 6 : ((__wbindgen_enum_DigitsKind.indexOf(arg0) + 1 || 6) - 1));
    }
    /**
     * @param {ModeKind} arg0
     */
    set mode(arg0) {
        wasm.__wbg_set_options_mode(this.__wbg_ptr, (__wbindgen_enum_ModeKind.indexOf(arg0) + 1 || 4) - 1);
    }
}
if (Symbol.dispose) Options.prototype[Symbol.dispose] = Options.prototype.free;

/**
 * @param {DigitsKind[]} digits
 * @returns {DigitsKind[]}
 */
export function digits_vec_echo(digits) {
    if (digits.length > 536870911) throw new Error('invalid malloc request');
    let len0, ptr0;
    try {
        len0 = digits.length >>> 0;
        if (len0 > 536870911) throw new Error('invalid malloc request');
        ptr0 = wasm.__wbindgen_malloc(len0 * 4, 4) >>> 0;
        const view0 = getDataViewMemory0();
        for (let j0 = 0; j0 < len0; j0++) {
            const e0 = digits[j0];
            const p0 = ptr0 + j0 * 4;
            view0.setInt32(p0 + 0, (__wbindgen_enum_DigitsKind.indexOf(e0) + 1 || 6) - 1, true);
        }
    } catch (e) {
        if (ptr0) wasm.__wbindgen_free(ptr0, len0 * 4, 4);
        throw e;
    }
    const ret = wasm.digits_vec_echo(ptr0, len0);
    const v2 = [];
    let p2 = ret[0];
    p2 = p2 >>> 0;
    const b2 = p2;
    try {
        const view2 = getDataViewMemory0();
        for (const end2 = p2 + ret[1] * 4; p2 < end2; p2 += 4) {
            const w2_0 = view2.getInt32(p2 + 0, true);
            v2.push(__wbindgen_enum_DigitsKind[w2_0]);
        }
    } finally {
        if (b2) wasm.__wbindgen_free(b2, ret[1] * 4, 4);
    }
    return v2;
}

/**
 * @param {ModeKind} mode
 * @returns {ModeKind}
 */
export function mode_echo(mode) {
    const ret = wasm.mode_echo((__wbindgen_enum_ModeKind.indexOf(mode) + 1 || 4) - 1);
    return __wbindgen_enum_ModeKind[ret];
}

/**
 * @param {DigitsKind | null} [digits]
 * @returns {DigitsKind | undefined}
 */
export function option_digits_echo(digits) {
    const ret = wasm.option_digits_echo(isLikeNone(digits) ? 6 : ((__wbindgen_enum_DigitsKind.indexOf(digits) + 1 || 6) - 1));
    return __wbindgen_enum_DigitsKind[ret];
}

/**
 * @param {Width} width
 * @returns {Width}
 */
export function width_echo(width) {
    const ret = wasm.width_echo(width);
    return ret;
}
export function __wbg___wbindgen_boolean_get_4f1baf9a00be3c74(arg0) {
    const v = arg0;
    const ret = typeof(v) === 'boolean' ? v : undefined;
    return isLikeNone(ret) ? 0xFFFFFF : ret ? 1 : 0;
}
export function __wbg___wbindgen_number_get_934b640d0889af78(arg0, arg1) {
    const obj = arg1;
    const ret = typeof(obj) === 'number' ? obj : undefined;
    getDataViewMemory0().setFloat64((arg0 >>> 0) + 8 * 1, isLikeNone(ret) ? 0 : ret, true);
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, !isLikeNone(ret), true);
}
export function __wbg___wbindgen_string_get_7ce8eee7fd327545(arg0, arg1) {
    const obj = arg1;
    const ret = typeof(obj) === 'string' ? obj : undefined;
    var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    var len1 = WASM_VECTOR_LEN;
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
}
export function __wbg___wbindgen_throw_4c88d8bf264fd984(arg0, arg1) {
    throw new Error(getStringFromWasm0(arg0, arg1));
}
export function __wbg_imported_mode_34cf2904613ff570(arg0) {
    const ret = imported_mode(__wbindgen_enum_ModeKind[arg0]);
    return isLikeNone(ret) ? 6 : ((__wbindgen_enum_DigitsKind.indexOf(ret) + 1 || 6) - 1);
}
export function __wbindgen_generic_0000000000000000(arg0) {
    // Cast intrinsic for `F64 -> Externref`.
    const ret = arg0;
    return ret;
}
export function __wbindgen_generic_0000000000000001(arg0, arg1) {
    // Cast intrinsic for `Ref(String) -> Externref`.
    const ret = getStringFromWasm0(arg0, arg1);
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
const __wbindgen_enum_DigitsKind = ["auto", 0, 1, -1, 0.5];


const __wbindgen_enum_ModeKind = [true, "x", "y"];
const OptionsFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_options_free(ptr, 1));

let cachedDataViewMemory0 = null;
function getDataViewMemory0() {
    if (cachedDataViewMemory0 === null || cachedDataViewMemory0.buffer.detached === true || (cachedDataViewMemory0.buffer.detached === undefined && cachedDataViewMemory0.buffer !== wasm.memory.buffer)) {
        cachedDataViewMemory0 = new DataView(wasm.memory.buffer);
    }
    return cachedDataViewMemory0;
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
