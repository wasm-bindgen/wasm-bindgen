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
    const e0 = p;
    if (!Array.isArray(e0) || e0.length !== 2) throw new Error('array contains a value of the wrong type');
    const t1_0 = e0[0];
    const t1_1 = e0[1];
    if (!Array.isArray(t1_1) || t1_1.length !== 2) throw new Error('array contains a value of the wrong type');
    const t2_0 = t1_1[0];
    const t2_1 = t1_1[1];
    const ptr0 = wasm.__wbindgen_malloc(24, 8) >>> 0;
    const view0 = getDataViewMemory0();
    view0.setInt32(ptr0 + 0, t1_0, true);
    view0.setFloat64(ptr0 + 8, t2_0, true);
    view0.setInt32(ptr0 + 16, t2_1, true);
    const ret = wasm.nested(ptr0);
    let v4;
    let p4 = ret;
    p4 = p4 >>> 0;
    const b4 = p4;
    try {
        const view4 = getDataViewMemory0();
        const w4_0 = view4.getInt32(p4 + 0, true);
        const w4_1 = view4.getFloat64(p4 + 8, true);
        const w4_2 = view4.getInt32(p4 + 16, true);
        v4 = [w4_0 >>> 0, [w4_1, w4_2 >>> 0]];
    } finally {
        if (b4) wasm.__wbindgen_free(b4, 24, 8);
    }
    return v4;
}

/**
 * @param {[number, string] | null} [p]
 * @returns {[number, string] | undefined}
 */
export function optional(p) {
    let ptr0 = 0;
    if (!isLikeNone(p)) {
        const e0 = p;
        if (!Array.isArray(e0) || e0.length !== 2) throw new Error('array contains a value of the wrong type');
        const t1_0 = e0[0];
        const t1_1 = e0[1];
        if (typeof t1_1 !== 'string') throw new Error('array contains a value of the wrong type');
        const val3 = +t1_0;
        const ptr2 = passStringToWasm0(t1_1, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len2 = WASM_VECTOR_LEN;
        ptr0 = wasm.__wbindgen_malloc(12, 4) >>> 0;
        const view0 = getDataViewMemory0();
        view0.setInt32(ptr0 + 0, val3, true);
        view0.setInt32(ptr0 + 4, ptr2, true);
        view0.setInt32(ptr0 + 8, len2, true);
    }
    const ret = wasm.optional(ptr0);
    let v6;
    if (ret !== 0) {
        let p6 = ret;
        p6 = p6 >>> 0;
        const b6 = p6;
        try {
            const view6 = getDataViewMemory0();
            const w6_0 = view6.getInt32(p6 + 0, true);
            const w6_1 = view6.getInt32(p6 + 4, true);
            const w6_2 = view6.getInt32(p6 + 8, true);
            v6 = [w6_0 >>> 0, getStringFromWasm0(w6_1, w6_2)];
        } finally {
            if (b6) {
                const cell7 = b6;
                const view7 = getDataViewMemory0();
                const w7_1 = view7.getInt32(cell7 + 4, true) >>> 0;
                const w7_2 = view7.getInt32(cell7 + 8, true) >>> 0;
                if (w7_1) { wasm.__wbindgen_free(w7_1, w7_2 * 1, 1); }
                wasm.__wbindgen_free(b6, 12, 4);
            }
        }
    }
    return v6;
}

/**
 * @param {[number, [number, number] | null | undefined]} p
 * @returns {[number, [number, number] | undefined]}
 */
export function optional_part(p) {
    const e0 = p;
    if (!Array.isArray(e0) || e0.length !== 2) throw new Error('array contains a value of the wrong type');
    const t1_0 = e0[0];
    const t1_1 = e0[1];
    const val4 = +t1_0;
    let ptr2 = 0;
    if (!isLikeNone(t1_1)) {
        const e2 = t1_1;
        if (!Array.isArray(e2) || e2.length !== 2) throw new Error('array contains a value of the wrong type');
        const t3_0 = e2[0];
        const t3_1 = e2[1];
        ptr2 = wasm.__wbindgen_malloc(16, 8) >>> 0;
        const view2 = getDataViewMemory0();
        view2.setFloat64(ptr2 + 0, t3_0, true);
        view2.setFloat64(ptr2 + 8, t3_1, true);
    }
    const ptr0 = wasm.__wbindgen_malloc(8, 4) >>> 0;
    const view0 = getDataViewMemory0();
    view0.setInt32(ptr0 + 0, val4, true);
    view0.setInt32(ptr0 + 4, ptr2, true);
    const ret = wasm.optional_part(ptr0);
    let v7;
    let p7 = ret;
    p7 = p7 >>> 0;
    const b7 = p7;
    try {
        const view7 = getDataViewMemory0();
        const w7_0 = view7.getInt32(p7 + 0, true);
        const w7_1 = view7.getInt32(p7 + 4, true);
        let v8;
        if (w7_1 !== 0) {
            let p8 = w7_1;
            p8 = p8 >>> 0;
            const view8 = getDataViewMemory0();
            const w8_0 = view8.getFloat64(p8 + 0, true);
            const w8_1 = view8.getFloat64(p8 + 8, true);
            v8 = [w8_0, w8_1];
        }
        v7 = [w7_0 >>> 0, v8];
    } finally {
        if (b7) {
            const cell9 = b7;
            const view9 = getDataViewMemory0();
            const w9_1 = view9.getInt32(cell9 + 4, true) >>> 0;
            if (w9_1) wasm.__wbindgen_free(w9_1, 16, 8);
            wasm.__wbindgen_free(b7, 8, 4);
        }
    }
    return v7;
}

/**
 * @param {([string, number])[]} v
 * @returns {([string, number])[]}
 */
export function padded(v) {
    let j0 = 0, len0, ptr0;
    try {
        len0 = v.length >>> 0;
        if (len0 > 134217727) throw new Error('invalid malloc request');
        ptr0 = wasm.__wbindgen_malloc(len0 * 16, 8) >>> 0;
        for (; j0 < len0; j0++) {
            const e0 = v[j0];
            if (!Array.isArray(e0) || e0.length !== 2) throw new Error('array contains a value of the wrong type');
            const t1_0 = e0[0];
            const t1_1 = e0[1];
            if (typeof t1_0 !== 'string') throw new Error('array contains a value of the wrong type');
            const val3 = +t1_1;
            const ptr2 = passStringToWasm0(t1_0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len2 = WASM_VECTOR_LEN;
            const view0 = getDataViewMemory0();
            const p0 = ptr0 + j0 * 16;
            view0.setInt32(p0 + 0, ptr2, true);
            view0.setInt32(p0 + 4, len2, true);
            view0.setFloat64(p0 + 8, val3, true);
        }
    } catch (e) {
        if (ptr0) {
            let view4 = getDataViewMemory0();
            for (let k4 = 0; k4 < j0; k4++) {
                const cell4 = ptr0 + k4 * 16;
                const w4_0 = view4.getInt32(cell4 + 0, true) >>> 0;
                const w4_1 = view4.getInt32(cell4 + 4, true) >>> 0;
                if (w4_0) {
                    wasm.__wbindgen_free(w4_0, w4_1 * 1, 1);
                    view4 = getDataViewMemory0();
                }
            }
            wasm.__wbindgen_free(ptr0, len0 * 16, 8);
        }
        throw e;
    }
    const ret = wasm.padded(ptr0, len0);
    const v6 = [];
    let p6 = ret[0];
    p6 = p6 >>> 0;
    const b6 = p6;
    try {
        const view6 = getDataViewMemory0();
        for (const end6 = p6 + ret[1] * 16; p6 < end6; p6 += 16) {
            const w6_0 = view6.getInt32(p6 + 0, true);
            const w6_1 = view6.getInt32(p6 + 4, true);
            const w6_2 = view6.getFloat64(p6 + 8, true);
            v6.push([getStringFromWasm0(w6_0, w6_1), w6_2]);
        }
    } finally {
        if (b6) {
            let view7 = getDataViewMemory0();
            for (let k7 = 0; k7 < ret[1]; k7++) {
                const cell7 = b6 + k7 * 16;
                const w7_0 = view7.getInt32(cell7 + 0, true) >>> 0;
                const w7_1 = view7.getInt32(cell7 + 4, true) >>> 0;
                if (w7_0) {
                    wasm.__wbindgen_free(w7_0, w7_1 * 1, 1);
                    view7 = getDataViewMemory0();
                }
            }
            wasm.__wbindgen_free(b6, ret[1] * 16, 8);
        }
    }
    return v6;
}

/**
 * @param {[number, string]} p
 * @returns {[number, string]}
 */
export function pair(p) {
    const e0 = p;
    if (!Array.isArray(e0) || e0.length !== 2) throw new Error('array contains a value of the wrong type');
    const t1_0 = e0[0];
    const t1_1 = e0[1];
    if (typeof t1_1 !== 'string') throw new Error('array contains a value of the wrong type');
    const val3 = +t1_0;
    const ptr2 = passStringToWasm0(t1_1, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len2 = WASM_VECTOR_LEN;
    const ptr0 = wasm.__wbindgen_malloc(12, 4) >>> 0;
    const view0 = getDataViewMemory0();
    view0.setInt32(ptr0 + 0, val3, true);
    view0.setInt32(ptr0 + 4, ptr2, true);
    view0.setInt32(ptr0 + 8, len2, true);
    const ret = wasm.pair(ptr0);
    let v6;
    let p6 = ret;
    p6 = p6 >>> 0;
    const b6 = p6;
    try {
        const view6 = getDataViewMemory0();
        const w6_0 = view6.getInt32(p6 + 0, true);
        const w6_1 = view6.getInt32(p6 + 4, true);
        const w6_2 = view6.getInt32(p6 + 8, true);
        v6 = [w6_0 >>> 0, getStringFromWasm0(w6_1, w6_2)];
    } finally {
        if (b6) {
            const cell7 = b6;
            const view7 = getDataViewMemory0();
            const w7_1 = view7.getInt32(cell7 + 4, true) >>> 0;
            const w7_2 = view7.getInt32(cell7 + 8, true) >>> 0;
            if (w7_1) { wasm.__wbindgen_free(w7_1, w7_2 * 1, 1); }
            wasm.__wbindgen_free(b6, 12, 4);
        }
    }
    return v6;
}

/**
 * @param {[number]} p
 * @returns {[number]}
 */
export function single(p) {
    const e0 = p;
    if (!Array.isArray(e0) || e0.length !== 1) throw new Error('array contains a value of the wrong type');
    const t1_0 = e0[0];
    const ptr0 = wasm.__wbindgen_malloc(8, 8) >>> 0;
    const view0 = getDataViewMemory0();
    view0.setFloat64(ptr0 + 0, t1_0, true);
    const ret = wasm.single(ptr0);
    let v3;
    let p3 = ret;
    p3 = p3 >>> 0;
    const b3 = p3;
    try {
        const view3 = getDataViewMemory0();
        const w3_0 = view3.getFloat64(p3 + 0, true);
        v3 = [w3_0];
    } finally {
        if (b3) wasm.__wbindgen_free(b3, 8, 8);
    }
    return v3;
}

/**
 * @param {[number, ([string, [number, number]])[]]} p
 * @returns {[number, ([string, [number, number]])[]]}
 */
export function tree(p) {
    const e0 = p;
    if (!Array.isArray(e0) || e0.length !== 2) throw new Error('array contains a value of the wrong type');
    const t1_0 = e0[0];
    const t1_1 = e0[1];
    if (!Array.isArray(t1_1) && !ArrayBuffer.isView(t1_1)) throw new Error('array contains a value of the wrong type');
    const val9 = +t1_0;
    let j2 = 0, len2, ptr2;
    try {
        len2 = t1_1.length >>> 0;
        if (len2 > 89478485) throw new Error('invalid malloc request');
        ptr2 = wasm.__wbindgen_malloc(len2 * 24, 8) >>> 0;
        for (; j2 < len2; j2++) {
            const e2 = t1_1[j2];
            if (!Array.isArray(e2) || e2.length !== 2) throw new Error('array contains a value of the wrong type');
            const t3_0 = e2[0];
            const t3_1 = e2[1];
            if (typeof t3_0 !== 'string') throw new Error('array contains a value of the wrong type');
            if (!Array.isArray(t3_1) || t3_1.length !== 2) throw new Error('array contains a value of the wrong type');
            const t5_0 = t3_1[0];
            const t5_1 = t3_1[1];
            const val6 = +t5_0;
            const val7 = +t5_1;
            const ptr4 = passStringToWasm0(t3_0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len4 = WASM_VECTOR_LEN;
            const view2 = getDataViewMemory0();
            const p2 = ptr2 + j2 * 24;
            view2.setInt32(p2 + 0, ptr4, true);
            view2.setInt32(p2 + 4, len4, true);
            view2.setFloat64(p2 + 8, val6, true);
            view2.setInt32(p2 + 16, val7, true);
        }
    } catch (e) {
        if (ptr2) {
            let view8 = getDataViewMemory0();
            for (let k8 = 0; k8 < j2; k8++) {
                const cell8 = ptr2 + k8 * 24;
                const w8_0 = view8.getInt32(cell8 + 0, true) >>> 0;
                const w8_1 = view8.getInt32(cell8 + 4, true) >>> 0;
                if (w8_0) {
                    wasm.__wbindgen_free(w8_0, w8_1 * 1, 1);
                    view8 = getDataViewMemory0();
                }
            }
            wasm.__wbindgen_free(ptr2, len2 * 24, 8);
        }
        throw e;
    }
    const ptr0 = wasm.__wbindgen_malloc(12, 4) >>> 0;
    const view0 = getDataViewMemory0();
    view0.setInt32(ptr0 + 0, val9, true);
    view0.setInt32(ptr0 + 4, ptr2, true);
    view0.setInt32(ptr0 + 8, len2, true);
    const ret = wasm.tree(ptr0);
    let v13;
    let p13 = ret;
    p13 = p13 >>> 0;
    const b13 = p13;
    try {
        const view13 = getDataViewMemory0();
        const w13_0 = view13.getInt32(p13 + 0, true);
        const w13_1 = view13.getInt32(p13 + 4, true);
        const w13_2 = view13.getInt32(p13 + 8, true);
        const v14 = [];
        let p14 = w13_1;
        p14 = p14 >>> 0;
        const view14 = getDataViewMemory0();
        for (const end14 = p14 + w13_2 * 24; p14 < end14; p14 += 24) {
            const w14_0 = view14.getInt32(p14 + 0, true);
            const w14_1 = view14.getInt32(p14 + 4, true);
            const w14_2 = view14.getFloat64(p14 + 8, true);
            const w14_3 = view14.getInt32(p14 + 16, true);
            v14.push([getStringFromWasm0(w14_0, w14_1), [w14_2, w14_3]]);
        }
        v13 = [w13_0 >>> 0, v14];
    } finally {
        if (b13) {
            const cell15 = b13;
            const view15 = getDataViewMemory0();
            const w15_1 = view15.getInt32(cell15 + 4, true) >>> 0;
            const w15_2 = view15.getInt32(cell15 + 8, true) >>> 0;
            if (w15_1) {
                let view16 = getDataViewMemory0();
                for (let k16 = 0; k16 < w15_2; k16++) {
                    const cell16 = w15_1 + k16 * 24;
                    const w16_0 = view16.getInt32(cell16 + 0, true) >>> 0;
                    const w16_1 = view16.getInt32(cell16 + 4, true) >>> 0;
                    if (w16_0) {
                        wasm.__wbindgen_free(w16_0, w16_1 * 1, 1);
                        view16 = getDataViewMemory0();
                    }
                }
                wasm.__wbindgen_free(w15_1, w15_2 * 24, 8);
            }
            wasm.__wbindgen_free(b13, 12, 4);
        }
    }
    return v13;
}

/**
 * @param {[number, number, boolean]} p
 * @returns {[number, number, boolean]}
 */
export function triple(p) {
    const e0 = p;
    if (!Array.isArray(e0) || e0.length !== 3) throw new Error('array contains a value of the wrong type');
    const t1_0 = e0[0];
    const t1_1 = e0[1];
    const t1_2 = e0[2];
    const ptr0 = wasm.__wbindgen_malloc(24, 8) >>> 0;
    const view0 = getDataViewMemory0();
    view0.setInt32(ptr0 + 0, t1_0, true);
    view0.setFloat64(ptr0 + 8, t1_1, true);
    view0.setInt32(ptr0 + 16, t1_2, true);
    const ret = wasm.triple(ptr0);
    let v3;
    let p3 = ret;
    p3 = p3 >>> 0;
    const b3 = p3;
    try {
        const view3 = getDataViewMemory0();
        const w3_0 = view3.getInt32(p3 + 0, true);
        const w3_1 = view3.getFloat64(p3 + 8, true);
        const w3_2 = view3.getInt32(p3 + 16, true);
        v3 = [w3_0, w3_1, w3_2 !== 0];
    } finally {
        if (b3) wasm.__wbindgen_free(b3, 24, 8);
    }
    return v3;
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
export function __wbg_lend_parts_70b18e888a9dcf3c(arg0) {
    const b0 = arg0 >>> 0;
    try {
        let v0;
        let p0 = b0;
        const view0 = getDataViewMemory0();
        const w0_0 = view0.getInt32(p0 + 0, true);
        const w0_1 = view0.getInt32(p0 + 4, true);
        const w0_2 = view0.getInt32(p0 + 8, true);
        v0 = [getStringFromWasm0(w0_0, w0_1), wasm.__wbindgen_externrefs.get(w0_2)];
        lend_parts(v0);
    } finally {
        if (b0) wasm.__wbindgen_free(b0, 12, 4);
    }
}
export function __wbg_lend_tuple_7de30e906862acb3(arg0, arg1, arg2, arg3) {
    const b0 = arg0 >>> 0;
    const b1 = arg1 >>> 0;
    const b2 = arg3 >>> 0;
    try {
        let v0;
        let p0 = b0;
        const view0 = getDataViewMemory0();
        const w0_0 = view0.getInt32(p0 + 0, true);
        const w0_1 = view0.getInt32(p0 + 4, true);
        const w0_2 = view0.getInt32(p0 + 8, true);
        v0 = [getStringFromWasm0(w0_0, w0_1), wasm.__wbindgen_externrefs.get(w0_2)];
        const v1 = [];
        let p1 = b1;
        const view1 = getDataViewMemory0();
        for (const end1 = p1 + arg2 * 12; p1 < end1; p1 += 12) {
            const w1_0 = view1.getInt32(p1 + 0, true);
            const w1_1 = view1.getInt32(p1 + 4, true);
            const w1_2 = view1.getInt32(p1 + 8, true);
            v1.push([getStringFromWasm0(w1_0, w1_1), w1_2 >>> 0]);
        }
        let v2;
        if (arg3 !== 0) {
            let p2 = b2;
            const view2 = getDataViewMemory0();
            const w2_0 = view2.getInt32(p2 + 0, true);
            const w2_1 = view2.getInt32(p2 + 4, true);
            const w2_2 = view2.getInt32(p2 + 8, true);
            v2 = [getStringFromWasm0(w2_0, w2_1), w2_2 >>> 0];
        }
        lend_tuple(v0, v1, v2);
    } finally {
        if (b0) wasm.__wbindgen_free(b0, 12, 4);
        if (b1) wasm.__wbindgen_free(b1, arg2 * 12, 4);
        if (b2) wasm.__wbindgen_free(b2, 12, 4);
    }
}
export function __wbg_take_pair_c0d91334878c0e6c() {
    const ret = take_pair();
    const e1 = ret;
    if (!Array.isArray(e1) || e1.length !== 2) throw new Error('array contains a value of the wrong type');
    const t2_0 = e1[0];
    const t2_1 = e1[1];
    if (typeof t2_1 !== 'string') throw new Error('array contains a value of the wrong type');
    const val4 = +t2_0;
    const ptr3 = passStringToWasm0(t2_1, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len3 = WASM_VECTOR_LEN;
    const ptr1 = wasm.__wbindgen_malloc(12, 4) >>> 0;
    const view1 = getDataViewMemory0();
    view1.setInt32(ptr1 + 0, val4, true);
    view1.setInt32(ptr1 + 4, ptr3, true);
    view1.setInt32(ptr1 + 8, len3, true);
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
