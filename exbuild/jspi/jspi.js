/* @ts-self-types="./jspi.d.ts" */

/**
 * Stress-tests that `__stack_pointer` is correctly restored after suspension
 * for arbitrary call depth and for heap allocations that occur after resume.
 *
 * The call tree recurses `depth` levels deep (each frame has a 1 KiB
 * shadow-stack local), suspends at the bottom, then allocates a `Vec` on
 * the way back up through every frame.
 *
 * ## Why this validates the shadow-stack invariant
 *
 * `__stack_pointer` is a Wasm *global*; JSPI preserves Wasm locals across
 * fiber switches but **not** globals.  If another fiber runs while this one
 * is suspended it would overwrite both the global and the shadow-stack
 * memory itself.  wasm-bindgen instruments every
 * `#[wasm_bindgen(suspending)]` import with an in-wasm wrapper that
 * evacuates the fiber's live shadow-stack region to the heap before
 * suspending, and copies it back — restoring `__stack_pointer` from a wasm
 * local — as the very first instructions after resume.  By the time any Rust
 * instruction executes after `block_on_promise` returns, the whole stack is
 * already correct — even after 20 nested frames and even when the very next
 * operation allocates from the heap.
 *
 * ## Expected return value
 *
 * `deep_alloc(N)` returns `1000 + N*(N+1)/2`.
 * For `deep_alloc(20)` the expected value is **1210**.
 * @param {number} depth
 * @returns {Promise<number>}
 */
export async function deep_alloc(depth) {
    const ret = await (__wbg_jspi_deep_alloc ??= WebAssembly.promising(wasm.deep_alloc))(depth);
    return ret >>> 0;
}

/**
 * Demonstrates that fibers use the full main shadow stack: ~96 KiB of live
 * stack frames survive a suspension with no size tuning required.
 *
 * wasm-bindgen instruments the module so that on suspension the fiber's live
 * shadow-stack region is evacuated to the heap and copied back — to the same
 * addresses — immediately on resume. Returns `49152`.
 * @returns {Promise<number>}
 */
export async function deep_stack() {
    const ret = await (__wbg_jspi_deep_stack ??= WebAssembly.promising(wasm.deep_stack))();
    return ret >>> 0;
}

/**
 * Sleep for `ms` milliseconds.
 *
 * This is a plain (non-`async`) Rust function, yet it awaits a `setTimeout`
 * promise via JSPI without blocking the browser's event loop.
 *
 * The `#[wasm_bindgen(jspi)]` attribute causes the generated JS glue to wrap
 * this export with `WebAssembly.promising`, so callers receive a `Promise`.
 * @param {number} ms
 * @returns {Promise<void>}
 */
export async function do_sleep(ms) {
    await (__wbg_jspi_do_sleep ??= WebAssembly.promising(wasm.do_sleep))(ms);
}
function __wbg_get_imports() {
    const import0 = {
        __proto__: null,
        __wbg___wbindgen_is_undefined_d7900680c4b516fa: function(arg0) {
            const ret = arg0 === undefined;
            return ret;
        },
        __wbg___wbindgen_jspi_spawn_poll_b93e9cecfa386611: function(arg0) {
            Promise.resolve().then(() => (__wbg_jspi_task_poll_promising ??= WebAssembly.promising(wasm.__wbg_jspi_task_poll))(arg0 >>> 0));
        },
        __wbg___wbindgen_jspi_suspend_256e42302bea4d59: ((__inner) => new WebAssembly.Suspending(function(...args) {
            try { return __inner.apply(this, args); }
            catch (e) { return Promise.reject(e); }
        }))(function(arg0) {
            const ret = arg0;
            return ret;
        }),
        __wbg___wbindgen_throw_a69a1cfc42edeaa0: function(arg0, arg1) {
            throw new Error(getStringFromWasm0(arg0, arg1));
        },
        __wbg_instanceof_Window_e13d1aa68bf947d7: function(arg0) {
            let result;
            try {
                result = arg0 instanceof Window;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_new_707fb093a71492f9: function(arg0, arg1) {
            try {
                var state0 = {a: arg0, b: arg1};
                var cb0 = (arg0, arg1) => {
                    const a = state0.a;
                    state0.a = 0;
                    try {
                        return wasm_bindgen_1b0af9cca54b009f___convert__closures_____invoke___js_sys_9275d5d160ac1c53___Function_fn_wasm_bindgen_1b0af9cca54b009f___JsValue_____wasm_bindgen_1b0af9cca54b009f___sys__Undefined___js_sys_9275d5d160ac1c53___Function_fn_wasm_bindgen_1b0af9cca54b009f___JsValue_____wasm_bindgen_1b0af9cca54b009f___sys__Undefined_______true_(a, state0.b, arg0, arg1);
                    } finally {
                        state0.a = a;
                    }
                };
                const ret = new Promise(cb0);
                return ret;
            } finally {
                state0.a = 0;
            }
        },
        __wbg_resolve_7beb272f3dce1fba: function(arg0) {
            const ret = Promise.resolve(arg0);
            return ret;
        },
        __wbg_setTimeout_7cb1d162df59ce43: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.setTimeout(arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_static_accessor_GLOBAL_5b59c807dad946c8: function() {
            const ret = typeof global === 'undefined' ? undefined : global;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_static_accessor_GLOBAL_THIS_50347cf7bb427660: function() {
            const ret = typeof globalThis === 'undefined' ? undefined : globalThis;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_static_accessor_SELF_88fdba72e177fcf4: function() {
            const ret = typeof self === 'undefined' ? undefined : self;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_static_accessor_WINDOW_7cd050778d82f47e: function() {
            const ret = typeof window === 'undefined' ? undefined : window;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbindgen_init_externref_table: function() {
            const table = wasm.__wbindgen_externrefs;
            table.set(0, undefined);
            table.set(1024, undefined);
            table.set(1025, null);
            table.set(1026, true);
            table.set(1027, false);
        },
        __wbindgen_jstag: WebAssembly.JSTag,
    };
    return {
        __proto__: null,
        "./jspi_bg.js": import0,
    };
}

function wasm_bindgen_1b0af9cca54b009f___convert__closures_____invoke___js_sys_9275d5d160ac1c53___Function_fn_wasm_bindgen_1b0af9cca54b009f___JsValue_____wasm_bindgen_1b0af9cca54b009f___sys__Undefined___js_sys_9275d5d160ac1c53___Function_fn_wasm_bindgen_1b0af9cca54b009f___JsValue_____wasm_bindgen_1b0af9cca54b009f___sys__Undefined_______true_(arg0, arg1, arg2, arg3) {
    wasm.wasm_bindgen_1b0af9cca54b009f___convert__closures_____invoke___js_sys_9275d5d160ac1c53___Function_fn_wasm_bindgen_1b0af9cca54b009f___JsValue_____wasm_bindgen_1b0af9cca54b009f___sys__Undefined___js_sys_9275d5d160ac1c53___Function_fn_wasm_bindgen_1b0af9cca54b009f___JsValue_____wasm_bindgen_1b0af9cca54b009f___sys__Undefined_______true_(arg0, arg1, arg2, arg3);
}

let __wbg_jspi_deep_alloc;

let __wbg_jspi_deep_stack;

let __wbg_jspi_do_sleep;

let __wbg_jspi_task_poll_promising;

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

function handleError(f, args) {
    try {
        return f.apply(this, args);
    } catch (e) {
        const idx = addToExternrefTable0(e);
        wasm.__wbindgen_exn_store(idx);
        return null;
    }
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

let wasmModule, wasmInstance, wasm;
function __wbg_finalize_init(instance, module) {
    wasmInstance = instance;
    wasm = instance.exports;
    wasmModule = module;
    cachedUint8ArrayMemory0 = null;
    wasm.__wbindgen_start();
    return wasm;
}

async function __wbg_load(module, imports) {
    if (typeof Response === 'function' && module instanceof Response) {
        if (!module.ok) {
            throw new Error(`failed to fetch Wasm: ${module.status} ${module.statusText} fetching '${module.url}'`);
        }

        if (typeof WebAssembly.instantiateStreaming === 'function') {
            try {
                return await WebAssembly.instantiateStreaming(module, imports);
            } catch (e) {
                const validResponse = expectedResponseType(module.type);

                if (validResponse && module.headers.get('Content-Type') !== 'application/wasm') {
                    console.warn("`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\n", e);

                } else { throw e; }
            }
        }

        const bytes = await module.arrayBuffer();
        return await WebAssembly.instantiate(bytes, imports);
    } else {
        const instance = await WebAssembly.instantiate(module, imports);

        if (instance instanceof WebAssembly.Instance) {
            return { instance, module };
        } else {
            return instance;
        }
    }

    function expectedResponseType(type) {
        switch (type) {
            case 'basic': case 'cors': case 'default': return true;
        }
        return false;
    }
}

function initSync(module) {
    if (wasm !== undefined) return wasm;


    if (module !== undefined) {
        if (Object.getPrototypeOf(module) === Object.prototype) {
            ({module} = module)
        } else {
            console.warn('using deprecated parameters for `initSync()`; pass a single object instead')
        }
    }

    const imports = __wbg_get_imports();
    if (!(module instanceof WebAssembly.Module)) {
        module = new WebAssembly.Module(module);
    }
    const instance = new WebAssembly.Instance(module, imports);
    return __wbg_finalize_init(instance, module);
}

let __wbg_init_promise;
async function __wbg_init(module_or_path) {
    if (wasm !== undefined) return wasm;
    if (__wbg_init_promise === undefined) {
        __wbg_init_promise = __wbg_init_once(module_or_path);
        __wbg_init_promise.catch(() => { __wbg_init_promise = undefined; });
    }
    return __wbg_init_promise;
}

async function __wbg_init_once(module_or_path) {

    if (module_or_path !== undefined) {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }

    if (module_or_path === undefined) {
        module_or_path = new URL('jspi_bg.wasm', import.meta.url);
    }
    const imports = __wbg_get_imports();

    if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
        module_or_path = fetch(module_or_path);
    }

    const { instance, module } = await __wbg_load(await module_or_path, imports);

    return __wbg_finalize_init(instance, module);
}

export { initSync, __wbg_init as default };
