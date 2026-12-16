use js_sys::{global, Array, Object, Promise, Reflect};
use wasm_bindgen::prelude::*;
use wasm_bindgen::{throw_str, JsValue};
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::wasm_bindgen_test;

// JS functions for testing unwind on JS throw (without catch/Result)
#[wasm_bindgen(module = "tests/wasm/unwind.js")]
extern "C" {
    // This JS function throws an error - no `catch` attribute, so it will unwind
    fn js_throw_error();

    // Check if the drop flag was set
    fn js_check_dropped() -> bool;

    // Reset the drop flag
    fn js_reset_dropped();

    // Call a Rust function that will call js_throw_error and catch the result
    #[wasm_bindgen(catch)]
    fn js_trigger_unwind_test() -> Result<(), JsValue>;

    // The same throwing function as an `experimental_generic_mono` import,
    // which calls JS through its own shim rather than a plain import
    #[wasm_bindgen(experimental_generic_mono, js_name = js_throw_error)]
    fn js_throw_error_generic<T: wasm_bindgen::convert::IntoWasmAbi>(value: T);

    // Call a Rust function that will call js_throw_error_generic
    #[wasm_bindgen(catch)]
    fn js_trigger_generic_unwind_test() -> Result<(), JsValue>;

    // An imported static whose getter throws. The throw poisons it, so it is
    // read only once.
    #[wasm_bindgen(thread_local_v2, js_namespace = throwing_static, js_name = value)]
    static THROWING_STATIC: JsValue;

    // Call a Rust function that will read THROWING_STATIC
    #[wasm_bindgen(catch)]
    fn js_trigger_static_unwind_test() -> Result<(), JsValue>;
}

// Array
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = Array, extends = Object, is_type_of = Array::is_array, typescript_type = "Array<any>")]
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub type ArrayUnwind;

    #[wasm_bindgen(constructor, js_class = Array)]
    pub fn new() -> ArrayUnwind;

    #[wasm_bindgen(method, js_class = Array)]
    pub fn push(this: &ArrayUnwind, value: &JsValue) -> u32;

    // Predicate throw or panic will panic, but be caught as Result::Err
    // Unless a WebAssembly.RuntimeError, in which case, abort propagates
    #[wasm_bindgen(method, catch, js_class = Array, js_name = every)]
    pub fn try_every_result(
        this: &ArrayUnwind,
        predicate: &mut dyn FnMut(JsValue, u32, Array) -> Result<bool, JsValue>,
    ) -> Result<bool, JsValue>;
    #[wasm_bindgen(method, catch, js_class = Array, js_name = every)]
    pub fn try_every_result_closure(
        this: &ArrayUnwind,
        predicate: &Closure<dyn FnMut(JsValue, u32, Array) -> Result<bool, JsValue>>,
    ) -> Result<bool, JsValue>;
    #[wasm_bindgen(method, catch, js_class = Array, js_name = every)]
    pub fn try_every_result_closure_borrow(
        this: &ArrayUnwind,
        predicate: &ScopedClosure<dyn FnMut(JsValue, u32, Array) -> Result<bool, JsValue>>,
    ) -> Result<bool, JsValue>;

    // The macro auto-injects `__WbgCb0: MaybeUnwindSafe + FnMut(...)` for &mut dyn FnMut
    // arguments, so callers must provide UnwindSafe closures when panic=unwind is active.
    // This is the same signature but named separately to test the macro-injected bound.
    #[wasm_bindgen(method, catch, js_class = Array, js_name = every)]
    pub fn try_every_result_aborting(
        this: &ArrayUnwind,
        predicate: &mut dyn FnMut(JsValue, u32, Array) -> Result<bool, JsValue>,
    ) -> Result<bool, JsValue>;
}

// global
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = setTimeout)]
    pub fn set_timeout(handler: &Closure<dyn FnMut()>);
}

macro_rules! js_array {
    ($($e:expr),*) => ({
        let __x = ArrayUnwind::new();
        $(__x.push(&JsValue::from($e));)*
        __x
    })
}

#[wasm_bindgen_test]
async fn try_promise_all() {
    let mut resolve_ = Default::default();
    // Wrap resolve_ in AssertUnwindSafe before moving into the closure: Promise::new's
    // executor is not called in a panic-catching context, so this is safe.
    let mut resolve_slot = core::panic::AssertUnwindSafe(&mut resolve_);
    let promise = Promise::new(&mut move |resolve, _reject| {
        **resolve_slot = resolve;
    });
    let closure1 = Closure::own(|_v| {
        panic!("CLOSURE PANIC");
    });
    let promise2 = promise.then(&closure1);
    let future = JsFuture::from(promise2);
    let closure2 = Closure::own(move || {
        resolve_
            .call1(&JsValue::undefined(), &JsValue::undefined())
            .unwrap();
    });
    set_timeout(&closure2);
    let result = future.await;
    assert!(result.is_err());
    let err = result.err().unwrap();
    let msg = Reflect::get(&err, &"message".into()).unwrap();
    assert_eq!(msg, "CLOSURE PANIC");
}

#[wasm_bindgen_test]
fn try_every() {
    let even = js_array![2, 4, 6, 8];
    Reflect::set(&global(), &"dropped".into(), &JsValue::FALSE).unwrap();
    Reflect::set(&global(), &"food".into(), &JsValue::FALSE).unwrap();
    assert!(even
        .try_every_result_closure(&Closure::own(|_, _, _| {
            struct Foo {}
            impl Drop for Foo {
                fn drop(&mut self) {
                    Reflect::set(&global(), &"dropped".into(), &JsValue::TRUE).unwrap();
                }
            }
            impl Foo {
                fn foo(&self) {
                    let _ = Reflect::set(&global(), &"food".into(), &JsValue::TRUE);
                }
            }
            let foo = Foo {};
            if std::hint::black_box(true) {
                panic!("PANIC");
            }
            foo.foo();
            Ok(true)
        }))
        .is_err());
    assert!(!Reflect::get(&global(), &"food".into())
        .unwrap()
        .as_bool()
        .unwrap());
    assert!(Reflect::get(&global(), &"dropped".into())
        .unwrap()
        .as_bool()
        .unwrap());
}

/// Test that `&mut dyn FnMut` closures ("yolo" closures) are unwind safe by
/// default. These stack-borrowed closures set the unwind-safe bit unconditionally,
/// so panics are caught and converted to JS exceptions with proper unwinding
/// (destructors run, no abort).
#[cfg(panic = "unwind")]
#[wasm_bindgen_test]
fn dyn_fnmut_unwind_safe_by_default() {
    Reflect::set(&global(), &"yolo_dropped".into(), &JsValue::FALSE).unwrap();
    Reflect::set(&global(), &"yolo_continued".into(), &JsValue::FALSE).unwrap();
    let result = js_array![2, 4, 6, 8].try_every_result_aborting(&mut |_, _, _| {
        struct DropGuard;
        impl Drop for DropGuard {
            fn drop(&mut self) {
                Reflect::set(&global(), &"yolo_dropped".into(), &JsValue::TRUE).unwrap();
            }
        }
        let _guard = DropGuard;
        if std::hint::black_box(true) {
            panic!("yolo closure panic");
        }
        Reflect::set(&global(), &"yolo_continued".into(), &JsValue::TRUE).unwrap();
        Ok(true)
    });
    // Panic should propagate as a JS error, not abort
    assert!(result.is_err(), "panic in &mut dyn FnMut should be caught");
    // Destructors should have run during unwind
    assert!(
        Reflect::get(&global(), &"yolo_dropped".into())
            .unwrap()
            .as_bool()
            .unwrap(),
        "Drop should run during unwind of &mut dyn FnMut"
    );
    // Should not have continued past the panic
    assert!(
        !Reflect::get(&global(), &"yolo_continued".into())
            .unwrap()
            .as_bool()
            .unwrap(),
        "should not continue past panic"
    );
}

/// Test that the macro-injected `MaybeUnwindSafe` bound on `&mut dyn FnMut` arguments
/// requires `AssertUnwindSafe` for non-unwind-safe captured values (like `Cell<T>`) when
/// `panic=unwind` is active, but allows plain closures that only capture unwind-safe types.
///
/// This is a compile-time verification: the test itself passing means the bound was
/// satisfied. The `Cell<bool>` capture requires explicit `AssertUnwindSafe` wrapping.
#[cfg(panic = "unwind")]
#[wasm_bindgen_test]
fn macro_injected_maybe_unwind_safe_bound() {
    // A plain bool is UnwindSafe, but &mut bool is not — wrap before capture.
    let mut flag = false;
    let mut flag_ref = core::panic::AssertUnwindSafe(&mut flag);
    let _ = js_array![1].try_every_result_aborting(&mut move |_, _, _| {
        **flag_ref = true;
        Ok(true)
    });
    assert!(flag);

    // Cell<bool> is NOT UnwindSafe (interior mutability). Must wrap with AssertUnwindSafe.
    let cell = std::cell::Cell::new(false);
    let cell_ref = core::panic::AssertUnwindSafe(&cell);
    let _ = js_array![1].try_every_result_aborting(&mut move |_, _, _| {
        cell_ref.set(true);
        Ok(true)
    });
    assert!(cell.get());
}

#[cfg(panic = "unwind")]
#[wasm_bindgen_test]
fn drop_throw_str_aborting() {
    Reflect::set(&global(), &"dropped_throw_str".into(), &JsValue::FALSE).unwrap();
    Reflect::set(&global(), &"food_throw_str".into(), &JsValue::FALSE).unwrap();
    assert!(js_array![0]
        .try_every_result(&mut |_, _, _| {
            struct Foo {}
            impl Drop for Foo {
                fn drop(&mut self) {
                    Reflect::set(&global(), &"dropped_throw_str".into(), &JsValue::TRUE).unwrap();
                }
            }
            impl Foo {
                fn foo(&self) {
                    let _ = Reflect::set(&global(), &"food_throw_str".into(), &JsValue::TRUE);
                }
            }
            let foo = Foo {};
            if std::hint::black_box(true) {
                throw_str("THROW_STR");
            }
            foo.foo();
            Ok(true)
        })
        .is_err());
    assert!(!Reflect::get(&global(), &"food_throw_str".into())
        .unwrap()
        .as_bool()
        .unwrap());
    assert!(Reflect::get(&global(), &"dropped_throw_str".into())
        .unwrap()
        .as_bool()
        .unwrap());
}

#[cfg(panic = "unwind")]
#[wasm_bindgen_test]
fn drop_throw_str() {
    Reflect::set(&global(), &"dropped_throw_str".into(), &JsValue::FALSE).unwrap();
    Reflect::set(&global(), &"food_throw_str".into(), &JsValue::FALSE).unwrap();
    {
        let mut func = |_, _, _| {
            struct Foo {}
            impl Drop for Foo {
                fn drop(&mut self) {
                    Reflect::set(&global(), &"dropped_throw_str".into(), &JsValue::TRUE).unwrap();
                }
            }
            impl Foo {
                fn foo(&self) {
                    let _ = Reflect::set(&global(), &"food_throw_str".into(), &JsValue::TRUE);
                }
            }
            let foo = Foo {};
            if std::hint::black_box(true) {
                throw_str("THROW_STR");
            }
            foo.foo();
            Ok(true)
        };
        let closure = ScopedClosure::borrow_mut(&mut func);
        assert!(js_array![0]
            .try_every_result_closure_borrow(&closure)
            .is_err());
    }
    assert!(!Reflect::get(&global(), &"food_throw_str".into())
        .unwrap()
        .as_bool()
        .unwrap());
    assert!(Reflect::get(&global(), &"dropped_throw_str".into())
        .unwrap()
        .as_bool()
        .unwrap());
}

/// Rust function exported to JS that calls a throwing JS function.
/// The JS throw should trigger unwinding, running the Drop impl.
#[wasm_bindgen]
pub fn rust_call_throwing_js() {
    struct DropGuard;
    impl Drop for DropGuard {
        fn drop(&mut self) {
            // Set a global flag that we can check from JS
            Reflect::set(&global(), &"unwind_drop_ran".into(), &JsValue::TRUE).unwrap();
        }
    }

    let _guard = DropGuard;

    // This JS function throws - since there's no `catch` attribute,
    // it should trigger unwinding in Rust (when panic=unwind)
    js_throw_error();

    // This line should never be reached
    Reflect::set(
        &global(),
        &"unwind_continued_after_throw".into(),
        &JsValue::TRUE,
    )
    .unwrap();
}

/// Test that a JS throw from an import without `catch` triggers unwinding and runs Drop
#[cfg(panic = "unwind")]
#[wasm_bindgen_test]
fn js_throw_triggers_unwind_and_drop() {
    // Reset state
    js_reset_dropped();
    Reflect::set(&global(), &"unwind_drop_ran".into(), &JsValue::FALSE).unwrap();
    Reflect::set(
        &global(),
        &"unwind_continued_after_throw".into(),
        &JsValue::FALSE,
    )
    .unwrap();

    // JS will call rust_call_throwing_js(), which calls js_throw_error()
    // The throw should unwind, run Drop, and propagate as an error

    let result = js_trigger_unwind_test();
    assert!(result.is_err(), "JS throw should propagate as error");

    // Verify the drop ran during unwinding
    assert!(
        Reflect::get(&global(), &"unwind_drop_ran".into())
            .unwrap()
            .as_bool()
            .unwrap(),
        "Drop should have run during unwind"
    );

    // Verify we didn't continue past the throw
    assert!(
        !Reflect::get(&global(), &"unwind_continued_after_throw".into())
            .unwrap()
            .as_bool()
            .unwrap(),
        "Should not have continued after JS throw"
    );
}

/// Like `rust_call_throwing_js`, through an `experimental_generic_mono` import.
#[wasm_bindgen]
pub fn rust_call_throwing_generic_js() {
    struct DropGuard;
    impl Drop for DropGuard {
        fn drop(&mut self) {
            Reflect::set(&global(), &"unwind_drop_ran".into(), &JsValue::TRUE).unwrap();
        }
    }

    let _guard = DropGuard;
    js_throw_error_generic(1u32);
    Reflect::set(
        &global(),
        &"unwind_continued_after_throw".into(),
        &JsValue::TRUE,
    )
    .unwrap();
}

/// Test that a JS throw from an `experimental_generic_mono` import without
/// `catch` triggers unwinding and runs Drop
#[cfg(panic = "unwind")]
#[wasm_bindgen_test]
fn generic_mono_js_throw_triggers_unwind_and_drop() {
    js_reset_dropped();
    let result = js_trigger_generic_unwind_test();
    assert!(result.is_err(), "JS throw should propagate as error");
    assert!(js_check_dropped(), "Drop should have run during unwind");
    assert!(
        !Reflect::get(&global(), &"unwind_continued_after_throw".into())
            .unwrap()
            .as_bool()
            .unwrap(),
        "Should not have continued after JS throw"
    );
}

/// Like `rust_call_throwing_js`, through an imported static whose getter throws.
#[wasm_bindgen]
pub fn rust_read_throwing_static() {
    struct DropGuard;
    impl Drop for DropGuard {
        fn drop(&mut self) {
            Reflect::set(&global(), &"unwind_drop_ran".into(), &JsValue::TRUE).unwrap();
        }
    }

    let _guard = DropGuard;
    THROWING_STATIC.with(|value| drop(value.clone()));
    Reflect::set(
        &global(),
        &"unwind_continued_after_throw".into(),
        &JsValue::TRUE,
    )
    .unwrap();
}

/// Test that a throw while reading an imported static triggers unwinding and
/// runs Drop. The static's initializer is reached through a function pointer,
/// so the caller keeps its cleanup whatever the import's ABI: this guards the
/// throw path rather than the ABI.
#[cfg(panic = "unwind")]
#[wasm_bindgen_test]
fn static_js_throw_triggers_unwind_and_drop() {
    js_reset_dropped();
    let result = js_trigger_static_unwind_test();
    assert!(result.is_err(), "JS throw should propagate as error");
    assert!(js_check_dropped(), "Drop should have run during unwind");
    assert!(
        !Reflect::get(&global(), &"unwind_continued_after_throw".into())
            .unwrap()
            .as_bool()
            .unwrap(),
        "Should not have continued after JS throw"
    );
}

// -- Compile-time unwind-safety check on exported methods --
//
// Under `panic = "unwind"`, the macro emits a type-level assertion that the
// receiver of `&self` / `&mut self` exports is `RefUnwindSafe`, and that
// reference arguments' pointees are `RefUnwindSafe`. This catches at compile
// time methods whose interior-mutable state could be silently torn by a
// caught panic (e.g. a `RefCell` left in `borrowed` state, a `Cell` updated
// halfway through an invariant-restoring sequence).
//
// The struct below intentionally has *no* interior mutability and so passes
// the check naturally. The test verifies that the runtime path still
// behaves correctly: a panicking `&mut self` method propagates as a JS
// error, drops run, and a subsequent call observes the in-place mutations
// that completed before the panic.

#[wasm_bindgen]
pub struct UnwindSafeCounter {
    n: u32,
    panicked_at: u32,
}

#[wasm_bindgen]
impl UnwindSafeCounter {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            n: 0,
            panicked_at: 0,
        }
    }

    pub fn n(&self) -> u32 {
        self.n
    }

    /// Increments and panics on the third call. Any state mutated before
    /// the panic remains visible afterwards.
    pub fn bump_panic_on_third(&mut self) {
        self.n += 1;
        if self.n == 3 {
            self.panicked_at = self.n;
            panic!("expected panic");
        }
    }

    pub fn panicked_at(&self) -> u32 {
        self.panicked_at
    }
}

// Negative cases — these would fail to compile under `panic = "unwind"`
// because their interior-mutable state is not `RefUnwindSafe`. They are
// kept here as `cfg(any())` to document the intended check; uncommenting
// either of them on a `panic = "unwind"` build produces a compile error
// pointing at `wasm_bindgen::__rt::assert_ref_unwind_safe` with a trace
// through the offending field type.
//
//     #[wasm_bindgen]
//     pub struct UnwindUnsafeCell { c: std::cell::Cell<u32> }
//     #[wasm_bindgen]
//     impl UnwindUnsafeCell {
//         pub fn bump(&mut self) { self.c.set(self.c.get() + 1); }
//     }
//
//     #[wasm_bindgen]
//     pub fn touch_cell(_c: &std::cell::RefCell<u32>) {}
//
// Users whose type is genuinely safe can opt in via either:
//   * `impl core::panic::RefUnwindSafe for MyType {}`, or
//   * wrapping interior-mutable fields in `std::panic::AssertUnwindSafe`.

/// Confirms that an exported `&mut self` method on a `RefUnwindSafe` struct
/// catches its panic correctly under `panic = "unwind"` and that completed
/// mutations remain observable on subsequent calls.
#[cfg(panic = "unwind")]
#[wasm_bindgen_test]
fn ref_unwind_safe_method_runtime_behavior() {
    let mut c = UnwindSafeCounter::new();

    // Two successful calls.
    c.bump_panic_on_third();
    c.bump_panic_on_third();
    assert_eq!(c.n(), 2);

    // Third call panics — JS-side observation handled by the test harness;
    // here we just demonstrate that subsequent calls still see the
    // pre-panic mutation (`n` was incremented to 3 before the panic).
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        c.bump_panic_on_third();
    }));
    assert!(result.is_err());
    assert_eq!(c.n(), 3);
    assert_eq!(c.panicked_at(), 3);
}

mod shadow_stack {
    use wasm_bindgen::prelude::*;
    use wasm_bindgen_test::wasm_bindgen_test;

    #[wasm_bindgen(module = "tests/wasm/unwind.js")]
    extern "C" {
        // `__stack_pointer` movement across `n` throwing calls to `f`
        fn js_closure_sp_drift(f: &Closure<dyn FnMut()>, n: u32) -> u32;

        // Same, calling the `sp_leak_panic` export directly
        fn js_export_sp_drift(n: u32) -> u32;
    }

    /// Address of a local in this call's own frame, which sits at whatever
    /// `__stack_pointer` holds on entry. Called from JS between panics it
    /// reports the live pointer; taking the address keeps the buffer on the
    /// shadow stack rather than in a wasm local.
    #[wasm_bindgen]
    pub fn sp_now() -> u32 {
        let buf = [0u8; 64];
        core::hint::black_box(buf.as_ptr()) as u32
    }

    /// Panics with a non-empty frame, so an abandoned one is measurable.
    #[wasm_bindgen]
    pub fn sp_leak_panic() {
        let buf = [0u8; 1024];
        core::hint::black_box(&buf);
        panic!("expected panic");
    }

    /// A panic thrown back out to JS abandons the shim's frame without
    /// rewinding `__stack_pointer`, unless the CLI wrapped the export.
    #[wasm_bindgen_test]
    fn escaping_panics_do_not_leak_shadow_stack() {
        let cb = Closure::own(|| sp_leak_panic());
        let drift = js_closure_sp_drift(&cb, 64);
        assert_eq!(drift, 0, "shadow stack lost {drift} bytes to 64 panics");
    }

    /// Same, through an export shim rather than a closure `invoke` shim.
    #[wasm_bindgen_test]
    fn escaping_panics_from_an_export_do_not_leak_shadow_stack() {
        let drift = js_export_sp_drift(64);
        assert_eq!(drift, 0, "shadow stack lost {drift} bytes to 64 panics");
    }
}

mod sequences {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    use wasm_bindgen::convert::{FromWasmAbi, WasmSlice};
    use wasm_bindgen::describe::WasmDescribe;
    use wasm_bindgen::prelude::*;
    use wasm_bindgen::SafeInteger;
    use wasm_bindgen_test::wasm_bindgen_test;

    static RECEIVED: AtomicU32 = AtomicU32::new(0);
    static LIVE: AtomicU32 = AtomicU32::new(0);

    struct Probe;

    impl WasmDescribe for Probe {
        fn describe() {}
    }

    impl FromWasmAbi for Probe {
        type Abi = u32;

        unsafe fn from_abi(js: u32) -> Self {
            RECEIVED.fetch_add(1, Relaxed);
            assert!(js % 2 == 0, "element {js}");
            LIVE.fetch_add(1, Relaxed);
            Probe
        }
    }

    impl Drop for Probe {
        fn drop(&mut self) {
            LIVE.fetch_sub(1, Relaxed);
        }
    }

    /// Rust owns every cell JS gave it, so each is received whichever
    /// elements' conversions unwind, and the first of them is what unwinds
    /// the sequence's.
    #[wasm_bindgen_test]
    fn a_sequence_is_received_whole_when_elements_unwind() {
        for (cells, first) in [
            (&[0u32, 1, 2, 4][..], "element 1"),
            (&[0, 3, 2, 1], "element 3"),
            (&[5, 7, 9, 11], "element 5"),
        ] {
            RECEIVED.store(0, Relaxed);
            let cells = WasmSlice::encode(cells, |n| *n);
            let decoded = catch_unwind(AssertUnwindSafe(|| unsafe { cells.try_decode::<Probe>() }));
            let payload = decoded.err().expect("a conversion panicked");
            assert_eq!(payload.downcast_ref::<String>().unwrap(), first);
            assert_eq!(RECEIVED.load(Relaxed), 4);
            assert_eq!(LIVE.load(Relaxed), 0);
        }
    }

    struct Loud(u32);

    impl WasmDescribe for Loud {
        fn describe() {}
    }

    impl FromWasmAbi for Loud {
        type Abi = u32;

        unsafe fn from_abi(js: u32) -> Self {
            Self::try_from_abi(js).unwrap()
        }

        unsafe fn try_from_abi(js: u32) -> Result<Self, &'static str> {
            RECEIVED.fetch_add(1, Relaxed);
            assert!(js != 1, "element {js}");
            if js == 3 {
                return Err("rejected");
            }
            LIVE.fetch_add(1, Relaxed);
            Ok(Loud(js))
        }
    }

    impl Drop for Loud {
        fn drop(&mut self) {
            LIVE.fetch_sub(1, Relaxed);
            assert!(self.0 < 10, "dropped {}", self.0);
        }
    }

    /// An element that unwinds as it's dropped, once another has failed, is
    /// one more to have unwound: the rest are still received and dropped.
    #[wasm_bindgen_test]
    fn a_sequence_is_received_whole_when_drops_unwind() {
        for (cells, first) in [
            (&[1u32, 10, 2, 11][..], "element 1"),
            (&[10, 11, 1, 2], "element 1"),
            (&[10, 3, 11, 2], "dropped 11"),
            (&[2, 3, 10, 1], "dropped 10"),
        ] {
            RECEIVED.store(0, Relaxed);
            let cells = WasmSlice::encode(cells, |n| *n);
            let decoded = catch_unwind(AssertUnwindSafe(|| unsafe { cells.try_decode::<Loud>() }));
            let payload = decoded.err().expect("a conversion or a drop panicked");
            assert_eq!(payload.downcast_ref::<String>().unwrap(), first);
            assert_eq!(RECEIVED.load(Relaxed), 4);
            assert_eq!(LIVE.load(Relaxed), 0);
        }
    }

    #[wasm_bindgen]
    pub fn unwind_safe_integers(v: Vec<SafeInteger<u64>>) -> usize {
        v.len()
    }

    #[wasm_bindgen(module = "tests/wasm/unwind.js")]
    extern "C" {
        fn js_unsafe_integers_message() -> String;
    }

    // An unsafe integer is a debug assertion's panic, one per element.
    #[cfg(debug_assertions)]
    #[wasm_bindgen_test]
    fn two_elements_that_panic_leave_the_module_alive() {
        assert_eq!(js_unsafe_integers_message(), "1.5 is not a safe integer");
        assert_eq!(unwind_safe_integers(vec![SafeInteger::from(1u64)]), 1);
    }
}
