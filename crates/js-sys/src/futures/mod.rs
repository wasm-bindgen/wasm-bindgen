//! Converting between JavaScript `Promise`s to Rust `Future`s.
//!
//! This module provides a bridge for working with JavaScript `Promise` types as
//! a Rust `Future`, and similarly contains utilities to turn a rust `Future`
//! into a JavaScript `Promise`. This can be useful when working with
//! asynchronous or otherwise blocking work in Rust (wasm), and provides the
//! ability to interoperate with JavaScript events and JavaScript I/O
//! primitives.
//!
//! There are three main interfaces in this module currently:
//!
//! 1. [**`JsFuture`**](./struct.JsFuture.html)
//!
//!    A type that is constructed with a `Promise` and can then be used as a
//!    `Future<Output = Result<JsValue, JsValue>>`. This Rust future will resolve
//!    or reject with the value coming out of the `Promise`.
//!
//! 2. [**`future_to_promise`**](./fn.future_to_promise.html)
//!
//!    Converts a Rust `Future<Output = Result<JsValue, JsValue>>` into a
//!    JavaScript `Promise`. The future's result will translate to either a
//!    resolved or rejected `Promise` in JavaScript.
//!
//! 3. [**`spawn_local`**](./fn.spawn_local.html)
//!
//!    Spawns a `Future<Output = ()>` on the current thread. This is the
//!    best way to run a `Future` in Rust without sending it to JavaScript.
//!
//! These three items should provide enough of a bridge to interoperate the two
//! systems and make sure that Rust/JavaScript can work together with
//! asynchronous and I/O work.

extern crate alloc;

#[cfg(not(target_feature = "atomics"))]
mod jspi;

use crate::Promise;
use alloc::vec::Vec;
use core::cell::RefCell;
use core::fmt;
use core::future::{Future, IntoFuture};
use core::marker::PhantomData;
use core::mem;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};
#[cfg(all(
    all(target_family = "wasm", not(target_os = "wasi")),
    feature = "std",
    panic = "unwind"
))]
use futures_util::FutureExt;
use wasm_bindgen::__rt::marker::ErasableGeneric;
#[cfg(all(
    all(target_family = "wasm", not(target_os = "wasi")),
    feature = "std",
    panic = "unwind"
))]
use wasm_bindgen::__rt::panic_to_panic_error;
use wasm_bindgen::__rt::wbg_cast;
use wasm_bindgen::convert::{FromWasmAbi, Upcast};
use wasm_bindgen::sys::Promising;
use wasm_bindgen::{prelude::*, JsGeneric};

#[cfg_attr(docsrs, doc(cfg(feature = "futures-core-03-stream")))]
#[cfg(feature = "futures-core-03-stream")]
pub mod stream;

mod queue;

#[cfg(all(target_os = "emscripten", wasm_bindgen_unstable_tokio))]
pub mod tokio;

/// Stand-in for unsupported targets: `#[wasm_bindgen(experimental_tokio)]`
/// expansions still resolve, and the unsatisfiable bound reports why at the
/// attribute instead of as an unresolved path.
#[cfg(not(all(target_os = "emscripten", wasm_bindgen_unstable_tokio)))]
#[doc(hidden)]
pub mod tokio {
    #[diagnostic::on_unimplemented(
        message = "`#[wasm_bindgen(experimental_tokio)]` is only supported on the \
                   `wasm32-unknown-emscripten` target with `--cfg wasm_bindgen_unstable_tokio`",
        label = "this async export is driven on a tokio event loop"
    )]
    pub trait ExperimentalTokioSupported {}

    pub struct EventLoop;

    impl EventLoop {
        pub fn new() -> EventLoop {
            EventLoop
        }

        pub fn current() -> EventLoop {
            EventLoop
        }

        pub fn schedule<F: ExperimentalTokioSupported, C>(&self, _future: F, _on_complete: C) {
            unreachable!()
        }
    }

    pub fn block_on<F: ExperimentalTokioSupported + core::future::Future>(_future: F) -> F::Output {
        unreachable!()
    }

    pub fn block_on_isolated<F: ExperimentalTokioSupported + core::future::Future>(
        _future: F,
    ) -> F::Output {
        unreachable!()
    }
}

mod task {
    use cfg_if::cfg_if;

    cfg_if! {
        if #[cfg(target_feature = "atomics")] {
            mod wait_async_polyfill;
            mod multithread;
            pub(crate) use multithread::*;

        } else {
            mod singlethread;
            pub(crate) use singlethread::*;
         }
    }
}

/// Runs a Rust `Future` on the current thread.
///
/// The `future` must be `'static` because it will be scheduled
/// to run in the background and cannot contain any stack references.
///
/// The `future` will always be run on the next microtask tick even if it
/// immediately returns `Poll::Ready`.
///
/// # JSPI
///
/// When called from within a JSPI context — a `#[wasm_bindgen(jspi)]` export
/// or a task itself spawned from one — the task's polls are entered through
/// a `WebAssembly.promising` boundary, so sync code reached from the future
/// may suspend via [`jspi_block_on_promise`]. The capability is inherited
/// transitively down the spawn tree; a suspension parks only that task's
/// poll. In modules that never use JSPI attributes this branch compiles to a
/// constant and no JSPI machinery is emitted.
///
/// # Panics
///
/// This function has the same panic behavior as `future_to_promise`.
#[inline]
pub fn spawn_local<F>(future: F)
where
    F: Future<Output = ()> + 'static,
{
    #[cfg(not(target_feature = "atomics"))]
    if jspi::in_context() {
        jspi::spawn_promising(future);
        return;
    }
    task::Task::spawn(future);
}

/// Suspend the current JSPI execution until `promise` settles, returning the
/// resolved value as `Ok` or the rejection reason as `Err` — without
/// blocking the event loop, and without an `async` call chain.
///
/// May only be called where a `WebAssembly.promising` frame is on the stack:
/// within a `#[wasm_bindgen(jspi)]` export, or a task spawned (transitively)
/// from a JSPI context. Calling it elsewhere throws a `SuspendError` at
/// runtime.
///
/// Promises are eager, so concurrency composes at the promise level: start
/// several JS calls, then suspend on each or on a `Promise::all` /
/// `Promise::race` combination. A Rust `Future` is awaited by suspending on
/// its completion promise: `jspi_block_on_promise(&future_to_promise(fut))`.
#[cfg(not(target_feature = "atomics"))]
#[deprecated(note = "JSPI support is experimental and subject to change; \
            `jspi_block_on_promise` requires a runtime with WebAssembly \
            JS Promise Integration enabled")]
pub fn jspi_block_on_promise(promise: &Promise) -> Result<JsValue, JsValue> {
    jspi::suspend(promise)
}

#[wasm_bindgen(raw_module = "__wbindgen_placeholder__")]
extern "C" {
    /// `promise.then()` with two functions that call `on_settle` with the
    /// key, whether the promise was rejected, and the value or reason.
    fn __wbindgen_promise_then(promise: &JsValue, on_settle: &OnSettle, id: u32, generation: u32);
}

type OnSettle = Closure<dyn Fn(u32, u32, u32, JsValue)>;

#[derive(Clone, Copy)]
struct Key {
    id: u32,
    generation: u32,
}

enum Slot {
    Pending(Option<Waker>),
    /// Whether it was fulfilled, and the value or reason.
    Settled(bool, JsValue),
}

/// The promises being awaited.
///
/// A promise can settle after its `JsFuture` was dropped, so what it calls
/// has to stay valid for as long as the promise lives. Rather than a pair of
/// closures per await that own the future's state, JS calls the one
/// `on_settle` closure with the key of a slot here. A slot's generation is
/// bumped when it is freed, so a late settlement finds a stale key instead of
/// the slot's next occupant.
///
/// Only borrowed to move state in and out: wakers are woken and dropped, and
/// JS is called, once the borrow has ended.
struct Settlements {
    slots: Vec<(u32, Option<Slot>)>,
    free: Vec<u32>,
}

impl Settlements {
    fn insert(&mut self, slot: Slot) -> Key {
        let id = match self.free.pop() {
            Some(id) => id,
            None => {
                self.slots.push((0, None));
                (self.slots.len() - 1) as u32
            }
        };
        let entry = &mut self.slots[id as usize];
        entry.1 = Some(slot);
        Key {
            id,
            generation: entry.0,
        }
    }

    fn get_mut(&mut self, key: Key) -> Option<&mut Slot> {
        match self.slots.get_mut(key.id as usize)? {
            (generation, slot) if *generation == key.generation => slot.as_mut(),
            _ => None,
        }
    }

    fn remove(&mut self, key: Key) -> Option<Slot> {
        let (generation, slot) = self.slots.get_mut(key.id as usize)?;
        if *generation != key.generation {
            return None;
        }
        let slot = slot.take()?;
        *generation = generation.wrapping_add(1);
        self.free.push(key.id);
        Some(slot)
    }
}

struct State {
    settlements: RefCell<Settlements>,
    on_settle: OnSettle,
}

fn with_state<R>(f: impl FnOnce(&State) -> R) -> R {
    use wasm_bindgen::__rt::LazyCell;

    #[cfg_attr(target_feature = "atomics", thread_local)]
    static STATE: LazyCell<State> = LazyCell::new(|| State {
        settlements: RefCell::new(Settlements {
            slots: Vec::new(),
            free: Vec::new(),
        }),
        on_settle: Closure::new(on_settle),
    });

    f(&STATE)
}

fn on_settle(id: u32, generation: u32, rejected: u32, value: JsValue) {
    let key = Key { id, generation };
    let task = with_state(|state| match state.settlements.borrow_mut().get_mut(key) {
        Some(slot @ Slot::Pending(_)) => {
            match mem::replace(slot, Slot::Settled(rejected == 0, value)) {
                Slot::Pending(task) => task,
                Slot::Settled(..) => unreachable!(),
            }
        }
        // The `JsFuture` was dropped, or a thenable settled twice.
        _ => None,
    });
    if let Some(task) = task {
        task.wake()
    }
}

/// A Rust `Future` backed by a JavaScript `Promise`.
///
/// This type is constructed with a JavaScript `Promise` object and translates
/// it to a Rust `Future`. This type implements the `Future` trait from the
/// `futures` crate and will either succeed or fail depending on what happens
/// with the JavaScript `Promise`.
///
/// A `JsFuture<T, E>` built from a `Promise<T, E>` resolves to
/// `Result<T, E>`. The fulfilled value is converted as a `T`, unchecked, as
/// any declared return is. The rejection reason is whatever JS threw, so it
/// converts through `E: From<JsValue>`, as a `catch` import's error does.
///
/// Currently this type is constructed with `JsFuture::from`.
pub struct JsFuture<T = JsValue, E = JsValue> {
    /// `None` once the result was returned.
    key: Option<Key>,
    convert: fn(bool, JsValue) -> Result<T, E>,
    _not_send: PhantomData<*const ()>,
}

impl<T: core::panic::UnwindSafe, E: core::panic::UnwindSafe> core::panic::UnwindSafe
    for JsFuture<T, E>
{
}

unsafe impl<T, E> ErasableGeneric for JsFuture<T, E> {
    type Repr = JsFuture<JsValue, JsValue>;
}

// Covariant in both the success and the rejection type, like `Promise<T, E>`.
impl<T, E, Target, ErrTarget> Upcast<JsFuture<Target, ErrTarget>> for JsFuture<T, E>
where
    T: Upcast<Target>,
    E: Upcast<ErrTarget>,
{
}

impl<T, E> fmt::Debug for JsFuture<T, E> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "JsFuture {{ ... }}")
    }
}

impl<T: FromWasmAbi + 'static, E: From<JsValue> + 'static> From<Promise<T, E>> for JsFuture<T, E> {
    fn from(js: Promise<T, E>) -> JsFuture<T, E> {
        // The settled value arrives as a `JsValue` whatever `T` is, and
        // becomes a `T` here through `T`'s own conversion (for a dynamic
        // union, its variant dispatcher). Between externref types the cast
        // is free.
        fn convert<T: FromWasmAbi, E: From<JsValue>>(ok: bool, value: JsValue) -> Result<T, E> {
            if ok {
                Ok(wbg_cast(value))
            } else {
                Err(E::from(value))
            }
        }

        let key = with_state(|state| {
            let key = state.settlements.borrow_mut().insert(Slot::Pending(None));
            __wbindgen_promise_then(js.unchecked_ref(), &state.on_settle, key.id, key.generation);
            key
        });
        JsFuture {
            key: Some(key),
            convert: convert::<T, E>,
            _not_send: PhantomData,
        }
    }
}

impl<T, E> Future for JsFuture<T, E> {
    type Output = Result<T, E>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
        let this = self.get_mut();
        let Some(key) = this.key else {
            return Poll::Pending;
        };
        let mut replaced = None;
        let settled = with_state(|state| {
            let mut settlements = state.settlements.borrow_mut();
            match settlements.get_mut(key) {
                Some(Slot::Pending(task)) => {
                    if !task.as_ref().is_some_and(|task| task.will_wake(cx.waker())) {
                        replaced = task.replace(cx.waker().clone());
                    }
                    None
                }
                _ => settlements.remove(key),
            }
        });
        drop(replaced);
        match settled {
            Some(Slot::Settled(ok, value)) => {
                this.key = None;
                Poll::Ready((this.convert)(ok, value))
            }
            _ => Poll::Pending,
        }
    }
}

impl<T, E> Drop for JsFuture<T, E> {
    fn drop(&mut self) {
        if let Some(key) = self.key.take() {
            let slot = with_state(|state| state.settlements.borrow_mut().remove(key));
            drop(slot);
        }
    }
}

impl<T: FromWasmAbi + 'static, E: From<JsValue> + 'static> IntoFuture for Promise<T, E> {
    type Output = Result<T, E>;
    type IntoFuture = JsFuture<T, E>;

    fn into_future(self) -> JsFuture<T, E> {
        JsFuture::from(self)
    }
}

/// Converts a Rust `Future` into a JavaScript `Promise`.
///
/// This function will take any future in Rust and schedule it to be executed,
/// returning a JavaScript `Promise` which can then be passed to JavaScript.
///
/// The `future` must be `'static` because it will be scheduled to run in the
/// background and cannot contain any stack references.
///
/// The returned `Promise` will be resolved or rejected when the future
/// completes, depending on whether it finishes with `Ok` or `Err`.
///
/// # Panics
///
/// Note that in Wasm panics are currently translated to aborts, but "abort" in
/// this case means that a JavaScript exception is thrown. The Wasm module is
/// still usable (likely erroneously) after Rust panics.
#[cfg(not(all(
    all(target_family = "wasm", not(target_os = "wasi")),
    feature = "std",
    panic = "unwind"
)))]
pub fn future_to_promise<F>(future: F) -> Promise
where
    F: Future<Output = Result<JsValue, JsValue>> + 'static,
{
    let mut future = Some(future);

    Promise::new_typed(&mut move |resolve, reject| {
        let future = future.take().unwrap_throw();

        spawn_local(async move {
            match future.await {
                Ok(val) => {
                    resolve.call(&JsValue::UNDEFINED, (&val,)).unwrap_throw();
                }
                Err(val) => {
                    reject.call(&JsValue::UNDEFINED, (&val,)).unwrap_throw();
                }
            }
        });
    })
}

/// Converts a Rust `Future` into a JavaScript `Promise`.
///
/// This function will take any future in Rust and schedule it to be executed,
/// returning a JavaScript `Promise` which can then be passed to JavaScript.
///
/// The `future` must be `'static` because it will be scheduled to run in the
/// background and cannot contain any stack references.
///
/// The returned `Promise` will be resolved or rejected when the future
/// completes, depending on whether it finishes with `Ok` or `Err`.
///
/// # Panics
///
/// If the `future` provided panics then the returned `Promise` will be rejected
/// with a PanicError.
#[cfg(all(
    all(target_family = "wasm", not(target_os = "wasi")),
    feature = "std",
    panic = "unwind"
))]
pub fn future_to_promise<F>(future: F) -> Promise
where
    F: Future<Output = Result<JsValue, JsValue>> + 'static + std::panic::UnwindSafe,
{
    // Wrap `future` in AssertUnwindSafe and move it into the closure so the closure
    // satisfies MaybeUnwindSafe (required when panic=unwind). Using `move` avoids
    // capturing a `&mut` reference, which is never UnwindSafe. The Promise executor
    // is not called inside a panic-catching context, so this is always safe.
    let mut future = core::panic::AssertUnwindSafe(Some(future));
    Promise::new(&mut move |resolve, reject| {
        let future = future.take().unwrap_throw();
        spawn_local(async move {
            // A future whose poll panicked is dropped by the end of this
            // statement and never polled again. `#[wasm_bindgen]` async
            // exports rely on this to assert their future `UnwindSafe`.
            let res = future.catch_unwind().await;
            match res {
                Ok(Ok(val)) => {
                    resolve.call(&JsValue::UNDEFINED, (&val,)).unwrap_throw();
                }
                Ok(Err(val)) => {
                    reject.call(&JsValue::UNDEFINED, (&val,)).unwrap_throw();
                }
                Err(val) => {
                    reject
                        .call(&JsValue::UNDEFINED, (&panic_to_panic_error(val),))
                        .unwrap_throw();
                }
            }
        });
    })
}

// Note: Once we bump MSRV, we can type future_to_promise with backwards compatible inference.
/// Converts a Rust `Future` into a corresponding typed JavaScript `Promise<T>`.
///
/// This function will take any future in Rust and schedule it to be executed,
/// returning a JavaScript `Promise` which can then be passed to JavaScript.
///
/// The `future` must be `'static` because it will be scheduled to run in the
/// background and cannot contain any stack references.
///
/// The returned `Promise` will be resolved or rejected when the future completes,
/// depending on whether it finishes with `Ok` or `Err`.
///
/// # Panics
///
/// Note that in Wasm panics are currently translated to aborts, but "abort" in
/// this case means that a JavaScript exception is thrown. The Wasm module is
/// still usable (likely erroneously) after Rust panics.
///
/// If the `future` provided panics then the returned `Promise` **will not
/// resolve**. Instead it will be a leaked promise. This is an unfortunate
/// limitation of Wasm currently that's hoped to be fixed one day!
pub fn future_to_promise_typed<T, F>(future: F) -> Promise<<T as Promising>::Resolution>
where
    F: Future<Output = Result<T, JsValue>> + 'static,
    T: Promising + FromWasmAbi + JsGeneric,
{
    let mut future = Some(future);

    Promise::new_typed(&mut move |resolve, reject| {
        let future = future.take().unwrap_throw();
        spawn_local(async move {
            match future.await {
                Ok(val) => {
                    resolve.call(&JsValue::UNDEFINED, (&val,)).unwrap_throw();
                }
                Err(val) => {
                    reject.call(&JsValue::UNDEFINED, (&val,)).unwrap_throw();
                }
            }
        });
    })
}
