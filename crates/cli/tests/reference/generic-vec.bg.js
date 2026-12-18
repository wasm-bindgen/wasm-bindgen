/**
 * @returns {(string[])[]}
 */
export function give_nested_strings() {
    const ret = wasm.give_nested_strings();
    const v1 = [];
    let p1 = ret[0];
    p1 = p1 >>> 0;
    const b1 = p1;
    try {
        const view1 = getDataViewMemory0();
        for (const end1 = p1 + ret[1] * 8; p1 < end1; p1 += 8) {
            const w1_0 = view1.getInt32(p1 + 0, true);
            const w1_1 = view1.getInt32(p1 + 4, true);
            const v2 = [];
            let p2 = w1_0;
            p2 = p2 >>> 0;
            const view2 = getDataViewMemory0();
            for (const end2 = p2 + w1_1 * 8; p2 < end2; p2 += 8) {
                const w2_0 = view2.getInt32(p2 + 0, true);
                const w2_1 = view2.getInt32(p2 + 4, true);
                v2.push(getStringFromWasm0(w2_0, w2_1));
            }
            v1.push(v2);
        }
    } finally {
        if (b1) {
            let view3 = getDataViewMemory0();
            for (let k3 = 0; k3 < ret[1]; k3++) {
                const cell3 = b1 + k3 * 8;
                const w3_0 = view3.getInt32(cell3 + 0, true) >>> 0;
                const w3_1 = view3.getInt32(cell3 + 4, true) >>> 0;
                if (w3_0) {
                    let view4 = getDataViewMemory0();
                    for (let k4 = 0; k4 < w3_1; k4++) {
                        const cell4 = w3_0 + k4 * 8;
                        const w4_0 = view4.getInt32(cell4 + 0, true) >>> 0;
                        const w4_1 = view4.getInt32(cell4 + 4, true) >>> 0;
                        if (w4_0) {
                            wasm.__wbindgen_free(w4_0, w4_1 * 1, 1);
                            view4 = getDataViewMemory0();
                        }
                    }
                    wasm.__wbindgen_free(w3_0, w3_1 * 8, 4);
                    view3 = getDataViewMemory0();
                }
            }
            wasm.__wbindgen_free(b1, ret[1] * 8, 4);
        }
    }
    return v1;
}

export function imports() {
    wasm.imports();
}

/**
 * @param {(Uint8Array | number[])[]} v
 * @returns {Uint8Array[]}
 */
export function nested(v) {
    let j0 = 0, len0, ptr0;
    try {
        len0 = v.length >>> 0;
        if (len0 > 268435455) throw new Error('invalid malloc request');
        ptr0 = wasm.__wbindgen_malloc(len0 * 8, 4) >>> 0;
        for (; j0 < len0; j0++) {
            const e0 = v[j0];
            if (!Array.isArray(e0) && !ArrayBuffer.isView(e0)) throw new Error('array contains a value of the wrong type');
            const ptr1 = passArray8ToWasm0(e0, wasm.__wbindgen_malloc);
            const len1 = WASM_VECTOR_LEN;
            const view0 = getDataViewMemory0();
            const p0 = ptr0 + j0 * 8;
            view0.setInt32(p0 + 0, ptr1, true);
            view0.setInt32(p0 + 4, len1, true);
        }
    } catch (e) {
        if (ptr0) {
            let view2 = getDataViewMemory0();
            for (let k2 = 0; k2 < j0; k2++) {
                const cell2 = ptr0 + k2 * 8;
                const w2_0 = view2.getInt32(cell2 + 0, true) >>> 0;
                const w2_1 = view2.getInt32(cell2 + 4, true) >>> 0;
                if (w2_0) {
                    wasm.__wbindgen_free(w2_0, w2_1 * 1, 1);
                    view2 = getDataViewMemory0();
                }
            }
            wasm.__wbindgen_free(ptr0, len0 * 8, 4);
        }
        throw e;
    }
    const ret = wasm.nested(ptr0, len0);
    const v4 = [];
    let p4 = ret[0];
    p4 = p4 >>> 0;
    const b4 = p4;
    try {
        const view4 = getDataViewMemory0();
        for (const end4 = p4 + ret[1] * 8; p4 < end4; p4 += 8) {
            const w4_0 = view4.getInt32(p4 + 0, true);
            const w4_1 = view4.getInt32(p4 + 4, true);
            v4.push(getArrayU8FromWasm0(w4_0, w4_1).slice());
        }
    } finally {
        if (b4) {
            let view5 = getDataViewMemory0();
            for (let k5 = 0; k5 < ret[1]; k5++) {
                const cell5 = b4 + k5 * 8;
                const w5_0 = view5.getInt32(cell5 + 0, true) >>> 0;
                const w5_1 = view5.getInt32(cell5 + 4, true) >>> 0;
                if (w5_0) {
                    wasm.__wbindgen_free(w5_0, w5_1 * 1, 1);
                    view5 = getDataViewMemory0();
                }
            }
            wasm.__wbindgen_free(b4, ret[1] * 8, 4);
        }
    }
    return v4;
}

/**
 * @param {(number | null | undefined)[]} v
 * @returns {(number | undefined)[]}
 */
export function opt_bytes(v) {
    let len0, ptr0;
    try {
        len0 = v.length >>> 0;
        if (len0 > 536870911) throw new Error('invalid malloc request');
        ptr0 = wasm.__wbindgen_malloc(len0 * 4, 4) >>> 0;
        const view0 = getDataViewMemory0();
        for (let j0 = 0; j0 < len0; j0++) {
            const e0 = v[j0];
            const p0 = ptr0 + j0 * 4;
            view0.setInt32(p0 + 0, isLikeNone(e0) ? 0xFFFFFF : e0, true);
        }
    } catch (e) {
        if (ptr0) wasm.__wbindgen_free(ptr0, len0 * 4, 4);
        throw e;
    }
    const ret = wasm.opt_bytes(ptr0, len0);
    const v2 = [];
    let p2 = ret[0];
    p2 = p2 >>> 0;
    const b2 = p2;
    try {
        const view2 = getDataViewMemory0();
        for (const end2 = p2 + ret[1] * 4; p2 < end2; p2 += 4) {
            const w2_0 = view2.getInt32(p2 + 0, true);
            v2.push(w2_0 === 0xFFFFFF ? undefined : w2_0);
        }
    } finally {
        if (b2) wasm.__wbindgen_free(b2, ret[1] * 4, 4);
    }
    return v2;
}

/**
 * @param {(any | null | undefined)[]} v
 * @returns {(any | undefined)[]}
 */
export function opt_foos(v) {
    let j0 = 0, len0, ptr0;
    try {
        len0 = v.length >>> 0;
        if (len0 > 536870911) throw new Error('invalid malloc request');
        ptr0 = wasm.__wbindgen_malloc(len0 * 4, 4) >>> 0;
        for (; j0 < len0; j0++) {
            const e0 = v[j0];
            const w0_0 = isLikeNone(e0) ? 0 : addToExternrefTable0(e0);
            const view0 = getDataViewMemory0();
            const p0 = ptr0 + j0 * 4;
            view0.setInt32(p0 + 0, w0_0, true);
        }
    } catch (e) {
        if (ptr0) {
            let view1 = getDataViewMemory0();
            for (let k1 = 0; k1 < j0; k1++) {
                const cell1 = ptr0 + k1 * 4;
                const w1_0 = view1.getInt32(cell1 + 0, true) >>> 0;
                wasm.__externref_table_dealloc(w1_0);
                view1 = getDataViewMemory0();
            }
            wasm.__wbindgen_free(ptr0, len0 * 4, 4);
        }
        throw e;
    }
    const ret = wasm.opt_foos(ptr0, len0);
    const v3 = [];
    let p3 = ret[0];
    p3 = p3 >>> 0;
    const b3 = p3;
    try {
        const view3 = getDataViewMemory0();
        for (const end3 = p3 + ret[1] * 4; p3 < end3; p3 += 4) {
            const w3_0 = view3.getInt32(p3 + 0, true);
            v3.push(wasm.__wbindgen_externrefs.get(w3_0));
        }
    } finally {
        if (b3) {
            let view4 = getDataViewMemory0();
            for (let k4 = 0; k4 < ret[1]; k4++) {
                const cell4 = b3 + k4 * 4;
                const w4_0 = view4.getInt32(cell4 + 0, true) >>> 0;
                wasm.__externref_table_dealloc(w4_0);
                view4 = getDataViewMemory0();
            }
            wasm.__wbindgen_free(b3, ret[1] * 4, 4);
        }
    }
    return v3;
}

/**
 * @param {bigint[]} v
 * @returns {bigint[]}
 */
export function wide(v) {
    let len0, ptr0;
    try {
        len0 = v.length >>> 0;
        if (len0 > 134217727) throw new Error('invalid malloc request');
        ptr0 = wasm.__wbindgen_malloc(len0 * 16, 8) >>> 0;
        const view0 = getDataViewMemory0();
        for (let j0 = 0; j0 < len0; j0++) {
            const e0 = v[j0];
            const p0 = ptr0 + j0 * 16;
            view0.setBigInt64(p0 + 0, e0, true);
            view0.setBigInt64(p0 + 8, e0 >> BigInt(64), true);
        }
    } catch (e) {
        if (ptr0) wasm.__wbindgen_free(ptr0, len0 * 16, 8);
        throw e;
    }
    const ret = wasm.wide(ptr0, len0);
    const v2 = [];
    let p2 = ret[0];
    p2 = p2 >>> 0;
    const b2 = p2;
    try {
        const view2 = getDataViewMemory0();
        for (const end2 = p2 + ret[1] * 16; p2 < end2; p2 += 16) {
            const w2_0 = view2.getBigInt64(p2 + 0, true);
            const w2_1 = view2.getBigInt64(p2 + 8, true);
            v2.push((BigInt.asUintN(64, w2_0) | (BigInt.asUintN(64, w2_1) << BigInt(64))));
        }
    } finally {
        if (b2) wasm.__wbindgen_free(b2, ret[1] * 16, 8);
    }
    return v2;
}
export function __wbg___wbindgen_throw_4c88d8bf264fd984(arg0, arg1) {
    throw new Error(getStringFromWasm0(arg0, arg1));
}
export function __wbg__wbg_cb_unref_09736879a3f67559(arg0) {
    arg0._wbg_cb_unref();
}
export function __wbg_give_opt_bytes_60d73cb3d49a34f5(arg0) {
    const ret = give_opt_bytes();
    let len1, ptr1;
    try {
        len1 = ret.length >>> 0;
        if (len1 > 536870911) throw new Error('invalid malloc request');
        ptr1 = wasm.__wbindgen_malloc(len1 * 4, 4) >>> 0;
        const view1 = getDataViewMemory0();
        for (let j1 = 0; j1 < len1; j1++) {
            const e1 = ret[j1];
            const p1 = ptr1 + j1 * 4;
            view1.setInt32(p1 + 0, isLikeNone(e1) ? 0xFFFFFF : e1, true);
        }
        getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
        getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
    } catch (e) {
        if (ptr1) wasm.__wbindgen_free(ptr1, len1 * 4, 4);
        throw e;
    }
}
export function __wbg_give_opt_foos_89f792e16b863db6(arg0) {
    const ret = give_opt_foos();
    let j1 = 0, len1, ptr1;
    try {
        len1 = ret.length >>> 0;
        if (len1 > 536870911) throw new Error('invalid malloc request');
        ptr1 = wasm.__wbindgen_malloc(len1 * 4, 4) >>> 0;
        for (; j1 < len1; j1++) {
            const e1 = ret[j1];
            const w1_0 = isLikeNone(e1) ? 0 : addToExternrefTable0(e1);
            const view1 = getDataViewMemory0();
            const p1 = ptr1 + j1 * 4;
            view1.setInt32(p1 + 0, w1_0, true);
        }
        getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
        getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
    } catch (e) {
        if (ptr1) {
            let view2 = getDataViewMemory0();
            for (let k2 = 0; k2 < j1; k2++) {
                const cell2 = ptr1 + k2 * 4;
                const w2_0 = view2.getInt32(cell2 + 0, true) >>> 0;
                wasm.__externref_table_dealloc(w2_0);
                view2 = getDataViewMemory0();
            }
            wasm.__wbindgen_free(ptr1, len1 * 4, 4);
        }
        throw e;
    }
}
export function __wbg_take_borrowed_closures_ecfd86a190534640(arg0, arg1) {
    const b0 = arg0 >>> 0;
    try {
        const v0 = [];
        let p0 = b0;
        const view0 = getDataViewMemory0();
        for (const end0 = p0 + arg1 * 4; p0 < end0; p0 += 4) {
            const w0_0 = view0.getInt32(p0 + 0, true);
            v0.push(wasm.__wbindgen_externrefs.get(w0_0));
        }
        take_borrowed_closures(v0);
    } finally {
        if (b0) wasm.__wbindgen_free(b0, arg1 * 4, 4);
    }
}
export function __wbg_take_opt_bytes_f444cd63983812da(arg0, arg1) {
    const b0 = arg0 >>> 0;
    try {
        const v0 = [];
        let p0 = b0;
        const view0 = getDataViewMemory0();
        for (const end0 = p0 + arg1 * 4; p0 < end0; p0 += 4) {
            const w0_0 = view0.getInt32(p0 + 0, true);
            v0.push(w0_0 === 0xFFFFFF ? undefined : w0_0);
        }
        take_opt_bytes(v0);
    } finally {
        if (b0) wasm.__wbindgen_free(b0, arg1 * 4, 4);
    }
}
export function __wbg_take_opt_foos_cba1deacf9e0e96b(arg0, arg1) {
    const b0 = arg0 >>> 0;
    try {
        const v0 = [];
        let p0 = b0;
        const view0 = getDataViewMemory0();
        for (const end0 = p0 + arg1 * 4; p0 < end0; p0 += 4) {
            const w0_0 = view0.getInt32(p0 + 0, true);
            v0.push(wasm.__wbindgen_externrefs.get(w0_0));
        }
        take_opt_foos(v0);
    } finally {
        if (b0) {
            let view1 = getDataViewMemory0();
            for (let k1 = 0; k1 < arg1; k1++) {
                const cell1 = b0 + k1 * 4;
                const w1_0 = view1.getInt32(cell1 + 0, true) >>> 0;
                wasm.__externref_table_dealloc(w1_0);
                view1 = getDataViewMemory0();
            }
            wasm.__wbindgen_free(b0, arg1 * 4, 4);
        }
    }
}
export function __wbindgen_generic_0000000000000000(arg0, arg1) {
    // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [], shim_idx: 2, ret: Unit, inner_ret: Some(Unit) }, mutable: false }) -> Externref`.
    const ret = makeClosure(arg0, arg1, wasm_bindgen_0000000000000001___convert__closures_____invoke_______true_);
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
function wasm_bindgen_0000000000000001___convert__closures_____invoke_______true_(arg0, arg1) {
    wasm.wasm_bindgen_0000000000000001___convert__closures_____invoke_______true_(arg0, arg1);
}

function addToExternrefTable0(obj) {
    const idx = wasm.__externref_table_alloc();
    wasm.__wbindgen_externrefs.set(idx, obj);
    return idx;
}

const CLOSURE_DTORS = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(state => wasm.__wbindgen_destroy_closure(state.a, state.b));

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

function makeClosure(arg0, arg1, f) {
    const state = { a: arg0, b: arg1, cnt: 1 };
    const real = (...args) => {

        // First up with a closure we increment the internal reference
        // count. This ensures that the Rust closure environment won't
        // be deallocated while we're invoking it.
        state.cnt++;
        try {
            return f(state.a, state.b, ...args);
        } finally {
            real._wbg_cb_unref();
        }
    };
    real._wbg_cb_unref = () => {
        if (--state.cnt === 0) {
            wasm.__wbindgen_destroy_closure(state.a, state.b);
            state.a = 0;
            CLOSURE_DTORS.unregister(state);
        }
    };
    CLOSURE_DTORS.register(real, state, state);
    return real;
}

function passArray8ToWasm0(arg, malloc) {
    const ptr = malloc(arg.length * 1, 1) >>> 0;
    getUint8ArrayMemory0().set(arg, ptr / 1);
    WASM_VECTOR_LEN = arg.length;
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

let WASM_VECTOR_LEN = 0;


let wasm;
export function __wbg_set_wasm(val) {
    wasm = val;
}
