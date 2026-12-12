export function call_imports() {
    wasm.call_imports();
}

/**
 * @param {boolean} ok
 * @returns {[number, number]}
 */
export function fallible(ok) {
    const ret = wasm.fallible(ok);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    let v1;
    let p1 = ret[0];
    p1 = p1 >>> 0;
    const b1 = p1;
    try {
        const view1 = getDataViewMemory0();
        const w1_0 = view1.getInt32(p1 + 0, true);
        const w1_1 = view1.getInt32(p1 + 4, true);
        v1 = [w1_0 >>> 0, w1_1 >>> 0];
    } finally {
        if (b1) wasm.__wbindgen_free(b1, 8, 4);
    }
    return v1;
}

/**
 * @param {[number, [number, number]]} p
 * @returns {[number, [number, number]]}
 */
export function nested(p) {
    {
        const e0 = p;
        if (!Array.isArray(e0) || e0.length !== 2) throw new Error('array contains a value of the wrong type');
        if (!Array.isArray(e0[1]) || e0[1].length !== 2) throw new Error('array contains a value of the wrong type');
    }
    const e0 = p;
    if (!Array.isArray(e0) || e0.length !== 2) throw new Error('array contains a value of the wrong type');
    if (!Array.isArray(e0[1]) || e0[1].length !== 2) throw new Error('array contains a value of the wrong type');
    const ptr0 = wasm.__wbindgen_malloc(24, 8) >>> 0;
    const view0 = getDataViewMemory0();
    view0.setInt32(ptr0 + 0, e0[0], true);
    view0.setFloat64(ptr0 + 8, e0[1][0], true);
    view0.setInt32(ptr0 + 16, e0[1][1], true);
    const ret = wasm.nested(ptr0);
    let v2;
    let p2 = ret;
    p2 = p2 >>> 0;
    const b2 = p2;
    try {
        const view2 = getDataViewMemory0();
        const w2_0 = view2.getInt32(p2 + 0, true);
        const w2_1 = view2.getFloat64(p2 + 8, true);
        const w2_2 = view2.getInt32(p2 + 16, true);
        v2 = [w2_0 >>> 0, [w2_1, w2_2 >>> 0]];
    } finally {
        if (b2) wasm.__wbindgen_free(b2, 24, 8);
    }
    return v2;
}

/**
 * @param {([string, number])[]} v
 * @returns {([string, number])[]}
 */
export function padded(v) {
    if (v.length > 134217727) throw new Error('invalid malloc request');
    for (let n0 = 0; n0 < v.length; n0++) {
        const e0 = v[n0];
        if (!Array.isArray(e0) || e0.length !== 2) throw new Error('array contains a value of the wrong type');
        if (typeof e0[0] !== 'string') throw new Error('array contains a value of the wrong type');
        const val2 = +(e0[1]);
    }
    let j0 = 0, len0, ptr0;
    try {
        len0 = v.length >>> 0;
        if (len0 > 134217727) throw new Error('invalid malloc request');
        ptr0 = wasm.__wbindgen_malloc(len0 * 16, 8) >>> 0;
        for (; j0 < len0; j0++) {
            const e0 = v[j0];
            if (!Array.isArray(e0) || e0.length !== 2) throw new Error('array contains a value of the wrong type');
            if (typeof e0[0] !== 'string') throw new Error('array contains a value of the wrong type');
            const val2 = +(e0[1]);
            const ptr1 = passStringToWasm0(e0[0], wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            const view0 = getDataViewMemory0();
            const p0 = ptr0 + j0 * 16;
            view0.setInt32(p0 + 0, ptr1, true);
            view0.setInt32(p0 + 4, len1, true);
            view0.setFloat64(p0 + 8, val2, true);
        }
    } catch (e) {
        if (ptr0) {
            let view3 = getDataViewMemory0();
            for (let k3 = 0; k3 < j0; k3++) {
                const cell3 = ptr0 + k3 * 16;
                const w3_0 = view3.getInt32(cell3 + 0, true) >>> 0;
                const w3_1 = view3.getInt32(cell3 + 4, true) >>> 0;
                if (w3_0) {
                    wasm.__wbindgen_free(w3_0, w3_1 * 1, 1);
                    view3 = getDataViewMemory0();
                }
            }
            wasm.__wbindgen_free(ptr0, len0 * 16, 8);
        }
        throw e;
    }
    const ret = wasm.padded(ptr0, len0);
    const v5 = [];
    let p5 = ret[0];
    p5 = p5 >>> 0;
    const b5 = p5;
    try {
        const view5 = getDataViewMemory0();
        for (const end5 = p5 + ret[1] * 16; p5 < end5; p5 += 16) {
            const w5_0 = view5.getInt32(p5 + 0, true);
            const w5_1 = view5.getInt32(p5 + 4, true);
            const w5_2 = view5.getFloat64(p5 + 8, true);
            v5.push([getStringFromWasm0(w5_0, w5_1), w5_2]);
        }
    } finally {
        if (b5) {
            let view6 = getDataViewMemory0();
            for (let k6 = 0; k6 < ret[1]; k6++) {
                const cell6 = b5 + k6 * 16;
                const w6_0 = view6.getInt32(cell6 + 0, true) >>> 0;
                const w6_1 = view6.getInt32(cell6 + 4, true) >>> 0;
                if (w6_0) {
                    wasm.__wbindgen_free(w6_0, w6_1 * 1, 1);
                    view6 = getDataViewMemory0();
                }
            }
            wasm.__wbindgen_free(b5, ret[1] * 16, 8);
        }
    }
    return v5;
}

/**
 * @param {[number, string]} p
 * @returns {[number, string]}
 */
export function pair(p) {
    {
        const e0 = p;
        if (!Array.isArray(e0) || e0.length !== 2) throw new Error('array contains a value of the wrong type');
        if (typeof e0[1] !== 'string') throw new Error('array contains a value of the wrong type');
        const val2 = +(e0[0]);
    }
    const e0 = p;
    if (!Array.isArray(e0) || e0.length !== 2) throw new Error('array contains a value of the wrong type');
    if (typeof e0[1] !== 'string') throw new Error('array contains a value of the wrong type');
    const val2 = +(e0[0]);
    const ptr1 = passStringToWasm0(e0[1], wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    const ptr0 = wasm.__wbindgen_malloc(12, 4) >>> 0;
    const view0 = getDataViewMemory0();
    view0.setInt32(ptr0 + 0, val2, true);
    view0.setInt32(ptr0 + 4, ptr1, true);
    view0.setInt32(ptr0 + 8, len1, true);
    const ret = wasm.pair(ptr0);
    let v5;
    let p5 = ret;
    p5 = p5 >>> 0;
    const b5 = p5;
    try {
        const view5 = getDataViewMemory0();
        const w5_0 = view5.getInt32(p5 + 0, true);
        const w5_1 = view5.getInt32(p5 + 4, true);
        const w5_2 = view5.getInt32(p5 + 8, true);
        v5 = [w5_0 >>> 0, getStringFromWasm0(w5_1, w5_2)];
    } finally {
        if (b5) {
            const cell6 = b5;
            const view6 = getDataViewMemory0();
            const w6_1 = view6.getInt32(cell6 + 4, true) >>> 0;
            const w6_2 = view6.getInt32(cell6 + 8, true) >>> 0;
            if (w6_1) { wasm.__wbindgen_free(w6_1, w6_2 * 1, 1); }
            wasm.__wbindgen_free(b5, 12, 4);
        }
    }
    return v5;
}
export function __wbg_Error_208446807d0d1e30(arg0, arg1) {
    const ret = Error(getStringFromWasm0(arg0, arg1));
    return ret;
}
export function __wbg___wbindgen_throw_4c88d8bf264fd984(arg0, arg1) {
    throw new Error(getStringFromWasm0(arg0, arg1));
}
export function __wbg_give_pair_3671af1fd0d779e2(arg0) {
    const b0 = arg0 >>> 0;
    try {
        let v0;
        let p0 = b0;
        const view0 = getDataViewMemory0();
        const w0_0 = view0.getInt32(p0 + 0, true);
        const w0_1 = view0.getInt32(p0 + 4, true);
        const w0_2 = view0.getInt32(p0 + 8, true);
        v0 = [w0_0 >>> 0, getStringFromWasm0(w0_1, w0_2)];
        give_pair(v0);
    } finally {
        if (b0) {
            const cell1 = b0;
            const view1 = getDataViewMemory0();
            const w1_1 = view1.getInt32(cell1 + 4, true) >>> 0;
            const w1_2 = view1.getInt32(cell1 + 8, true) >>> 0;
            if (w1_1) { wasm.__wbindgen_free(w1_1, w1_2 * 1, 1); }
            wasm.__wbindgen_free(b0, 12, 4);
        }
    }
}
export function __wbg_take_pair_c0d91334878c0e6c() {
    const ret = take_pair();
    {
        const e1 = ret;
        if (!Array.isArray(e1) || e1.length !== 2) throw new Error('array contains a value of the wrong type');
        if (typeof e1[1] !== 'string') throw new Error('array contains a value of the wrong type');
        const val3 = +(e1[0]);
    }
    const e1 = ret;
    if (!Array.isArray(e1) || e1.length !== 2) throw new Error('array contains a value of the wrong type');
    if (typeof e1[1] !== 'string') throw new Error('array contains a value of the wrong type');
    const val3 = +(e1[0]);
    const ptr2 = passStringToWasm0(e1[1], wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len2 = WASM_VECTOR_LEN;
    const ptr1 = wasm.__wbindgen_malloc(12, 4) >>> 0;
    const view1 = getDataViewMemory0();
    view1.setInt32(ptr1 + 0, val3, true);
    view1.setInt32(ptr1 + 4, ptr2, true);
    view1.setInt32(ptr1 + 8, len2, true);
    return ptr1;
}
export function __wbindgen_init_externref_table() {
    const table = wasm.__wbindgen_externrefs;
    table.set(0, undefined);
    table.set(1024, undefined);
    table.set(1025, null);
    table.set(1026, true);
    table.set(1027, false);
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
