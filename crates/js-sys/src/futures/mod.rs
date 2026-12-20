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
use alloc::rc::Rc;
use core::cell::RefCell;
use core::fmt;
use core::future::{Future, IntoFuture};
use core::mem;
use core::panic::AssertUnwindSafe;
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
use wasm_bindgen::convert::{FromWasmAbi, Upcast};
use wasm_bindgen::sys::Promising;
use wasm_bindgen::{prelude::*, JsError, JsGeneric};

#[cfg_attr(docsrs, doc(cfg(feature = "futures-core-03-stream")))]
#[cfg(feature = "futures-core-03-stream")]
pub mod stream;

mod queue;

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

enum Inner<T = JsValue, E = JsValue> {
    /// `then` has not returned yet.
    Init,
    Pending {
        task: Option<Waker>,
        callbacks: (
            Closure<dyn FnMut(T) -> Result<(), JsError>>,
            Closure<dyn FnMut(JsValue) -> Result<(), JsError>>,
        ),
    },
    Ready(Result<T, E>),
    /// The result was returned, or the future was dropped.
    Done,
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
    inner: Rc<RefCell<Inner<T, E>>>,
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

impl JsFuture {
    /// Creates a `JsFuture` from any JavaScript value or thenable (an object with
    /// a `.then()` method) by assimilating it via `Promise.resolve()`.
    ///
    /// Unlike `JsFuture::from(val.dyn_into::<Promise>()?)`, this works on custom
    /// thenables that are not `instanceof Promise` (such as RPC promises), as well
    /// as plain values and native `Promise`s (which `Promise.resolve` returns
    /// unchanged).
    pub fn from_thenable(thenable: &JsValue) -> JsFuture {
        JsFuture::from(Promise::resolve(thenable))
    }
}

impl<T: FromWasmAbi + 'static, E: From<JsValue> + 'static> JsFuture<T, E> {
    /// Typed variant of [`JsFuture::from_thenable`].
    pub fn from_thenable_typed(thenable: &JsValue) -> JsFuture<T, E> {
        JsFuture::from(Promise::resolve(thenable).unchecked_into::<Promise<T, E>>())
    }
}

// `FromWasmAbi` is what the closure shim invokes on the resolved value;
// no layout equivalence with `JsValue` is required at this seam — the
// per-type `from_abi` does the conversion (e.g. for dynamic unions it
// runs the variant dispatcher).
impl<T: FromWasmAbi + 'static, E: From<JsValue> + 'static> From<Promise<T, E>> for JsFuture<T, E> {
    fn from(js: Promise<T, E>) -> JsFuture<T, E> {
        // Use the `then` method to schedule two callbacks, one for the
        // resolved value and one for the rejected value. We're currently
        // assuming that JS engines will unconditionally invoke precisely one of
        // these callbacks, no matter what.
        //
        // We have no way to cancel the callbacks getting invoked when this
        // `JsFuture` is dropped, so no matter when they are invoked they have
        // to be valid to call, which means they have to be self-contained.
        // Through the `Closure::once` and some `Rc`-trickery we can arrange
        // for both instances of `Closure`, and the `Rc`, to all be destroyed
        // once the first one is called. A `JsFuture` dropped before that
        // hands them to the JS GC instead, see its `Drop`.
        let state = Rc::new(RefCell::new(Inner::<T, E>::Init));

        fn finish<T, E>(state: &RefCell<Inner<T, E>>, val: Result<T, E>) {
            let task = {
                let mut state = state.borrow_mut();
                match mem::replace(&mut *state, Inner::Done) {
                    Inner::Pending { task, callbacks } => {
                        // First up drop our closures as they'll never be
                        // invoked again and this is our chance to clean up
                        // their state.
                        drop(callbacks);

                        // Next, store the value into the internal state.
                        *state = Inner::Ready(val);
                        task
                    }
                    // A dropped `JsFuture` has no use for `val`.
                    Inner::Done => return,
                    // Left in place so that a second synchronous call
                    // panics as well.
                    Inner::Init => {
                        *state = Inner::Init;
                        panic!("finish: called before `then` returned")
                    }
                    Inner::Ready(_) => panic!("finish: called twice"),
                }
            };

            // And then finally if any task was waiting on the value wake it up and
            // let them know it's there.
            if let Some(task) = task {
                task.wake()
            }
        }

        let resolve = {
            let state = AssertUnwindSafe(state.clone());
            Closure::once(move |val: T| {
                finish(&*state, Ok(val));
                Ok(())
            })
        };

        let reject = {
            let state = AssertUnwindSafe(state.clone());
            Closure::once(move |val: JsValue| {
                finish(&*state, Err(E::from(val)));
                Ok(())
            })
        };

        let js: Promise<T> = js.unchecked_into();
        let _ = js.then_with_reject(&resolve, &reject);

        *state.borrow_mut() = Inner::Pending {
            task: None,
            callbacks: (resolve, reject),
        };

        JsFuture { inner: state }
    }
}

impl<T, E> Future for JsFuture<T, E> {
    type Output = Result<T, E>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
        let mut inner = self.inner.borrow_mut();

        // If our value has yet to come in then we arrange ourselves to get
        // woken up once it does...
        if let Inner::Pending { task, .. } = &mut *inner {
            *task = Some(cx.waker().clone());
            return Poll::Pending;
        }

        // ... otherwise we return it
        match mem::replace(&mut *inner, Inner::Done) {
            Inner::Ready(val) => Poll::Ready(val),
            _ => Poll::Pending,
        }
    }
}

impl<T, E> Drop for JsFuture<T, E> {
    fn drop(&mut self) {
        if let Ok(mut inner) = self.inner.try_borrow_mut() {
            // Still pending: the callbacks own the state, and the state owns
            // them, until the promise settles. A promise that never does
            // would keep both for good, so they go to the JS GC, which frees
            // them with the promise.
            if let Inner::Pending {
                callbacks: (resolve, reject),
                ..
            } = mem::replace(&mut *inner, Inner::Done)
            {
                drop(resolve.into_js_value());
                drop(reject.into_js_value());
            }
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

/// Like [`future_to_promise`], but does not require `F: UnwindSafe` when
/// compiled with `panic = "unwind"`.
///
/// Panics in `future` are still caught and converted into a rejected `Promise`
/// when `panic = "unwind"` is enabled. Unwind safety is assumed, matching
/// [`core::panic::AssertUnwindSafe`].
pub fn future_to_promise_assert_unwind_safe<F>(future: F) -> Promise
where
    F: Future<Output = Result<JsValue, JsValue>> + 'static,
{
    #[cfg(all(
        all(target_family = "wasm", not(target_os = "wasi")),
        feature = "std",
        panic = "unwind"
    ))]
    {
        future_to_promise(core::panic::AssertUnwindSafe(future))
    }
    #[cfg(not(all(
        all(target_family = "wasm", not(target_os = "wasi")),
        feature = "std",
        panic = "unwind"
    )))]
    {
        future_to_promise(future)
    }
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
