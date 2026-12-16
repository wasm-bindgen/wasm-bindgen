use futures_channel::oneshot;
use js_sys::{futures::future_to_promise, futures::spawn_local, futures::JsFuture, Promise};
use std::ops::FnMut;
use wasm_bindgen::prelude::*;
use wasm_bindgen_test::*;

// IntoFuture — direct promise.await
#[wasm_bindgen_test]
async fn promise_await_resolve() {
    let p = Promise::resolve(&JsValue::from(42));
    let x = p.await.unwrap();
    assert_eq!(x, 42);
}

#[wasm_bindgen_test]
async fn promise_await_reject() {
    let p = Promise::<JsValue>::reject(&JsValue::from(42));
    let e = p.await.unwrap_err();
    assert_eq!(e, 42);
}

#[wasm_bindgen_test]
async fn typed_promise_await() {
    use js_sys::Number;
    let p: Promise<Number> = Promise::resolve(&Number::from(99.0));
    let n: Number = p.await.unwrap();
    assert_eq!(n.value_of(), 99.0);
}

// JsFuture
#[wasm_bindgen_test]
async fn promise_resolve_is_ok_future() {
    let p = Promise::resolve(&JsValue::from(42));
    let x = JsFuture::from(p).await.unwrap();
    assert_eq!(x, 42);
}

#[wasm_bindgen_test]
async fn promise_reject_is_error_future() {
    let p = Promise::<JsValue>::reject(&JsValue::from(42));
    let e = JsFuture::from(p).await.unwrap_err();
    assert_eq!(e, 42);
}

#[wasm_bindgen_test]
fn debug_jsfuture() {
    let p = Promise::resolve(&JsValue::from(42));
    let f = JsFuture::from(p);
    assert_eq!(&format!("{:?}", f), "JsFuture { ... }");
}

#[wasm_bindgen_test]
async fn can_create_multiple_futures_from_same_promise() {
    let promise = Promise::resolve(&JsValue::null());
    let a = JsFuture::from(promise.clone());
    let b = JsFuture::from(promise);
    a.await.unwrap();
    b.await.unwrap();
}

#[wasm_bindgen_test]
fn dropping_pending_future_releases_waker() {
    use std::future::Future;
    use std::sync::Arc;
    use std::task::{Context, Wake, Waker};

    struct Noop;
    impl Wake for Noop {
        fn wake(self: Arc<Self>) {}
    }

    let wake = Arc::new(Noop);
    let waker = Waker::from(wake.clone());
    let promise: Promise<JsValue> = Promise::new(&mut |_, _| {});
    let mut future = Box::pin(JsFuture::from(promise));
    assert!(future
        .as_mut()
        .poll(&mut Context::from_waker(&waker))
        .is_pending());
    drop(waker);
    assert_eq!(Arc::strong_count(&wake), 2);
    drop(future);
    assert_eq!(Arc::strong_count(&wake), 1);
}

#[wasm_bindgen_test]
fn dropping_pending_future_releases_callbacks() {
    let live = wasm_bindgen::externref_heap_live_count();
    let promise: Promise<JsValue> = Promise::new(&mut |_, _| {});
    drop(JsFuture::from(promise));
    assert_eq!(wasm_bindgen::externref_heap_live_count(), live);
}

#[wasm_bindgen_test]
async fn promise_settles_after_future_dropped() {
    let live = wasm_bindgen::externref_heap_live_count();

    let resolved = Promise::resolve(&JsValue::from(42));
    drop(JsFuture::from(resolved.clone()));
    assert_eq!(JsFuture::from(resolved).await.unwrap(), 42);

    let rejected = Promise::<JsValue>::reject(&JsValue::from(42));
    drop(JsFuture::from(rejected.clone()));
    assert_eq!(JsFuture::from(rejected).await.unwrap_err(), 42);

    assert_eq!(wasm_bindgen::externref_heap_live_count(), live);
}

#[wasm_bindgen(
    inline_js = "export function sync_thenable() { return { then(resolve) { resolve(1); } }; }"
)]
extern "C" {
    fn sync_thenable() -> Promise;
}

#[wasm_bindgen_test]
#[should_panic(expected = "finish: called before `then` returned")]
fn synchronous_thenable_panics() {
    drop(JsFuture::from(sync_thenable()));
}

// future_to_promise
#[wasm_bindgen_test]
async fn ok_future_is_resolved_promise() {
    let p = future_to_promise(async { Ok(JsValue::from(42)) });
    let x = JsFuture::from(p).await.unwrap();
    assert_eq!(x, 42);
}

#[wasm_bindgen_test]
async fn error_future_is_rejected_promise() {
    let p = future_to_promise(async { Err(JsValue::from(42)) });
    let e = JsFuture::from(p).await.unwrap_err();
    assert_eq!(e, 42);
}

// spawn_local
#[wasm_bindgen]
extern "C" {
    fn setTimeout(c: &Closure<dyn FnMut()>);
}

#[wasm_bindgen_test]
async fn oneshot_works() {
    let (tx, rx) = oneshot::channel::<u32>();
    let mut tx = Some(tx);
    let closure = Closure::wrap(Box::new(move || {
        drop(tx.take().unwrap());
    }) as Box<dyn FnMut()>);
    setTimeout(&closure);
    closure.forget();
    rx.await.unwrap_err();
}

#[wasm_bindgen_test]
async fn spawn_local_runs() {
    let (tx, rx) = oneshot::channel::<u32>();
    spawn_local(async {
        tx.send(42).unwrap();
    });
    assert_eq!(rx.await.unwrap(), 42);
}

// Uses promise.then() which has different signatures under stable vs unstable APIs.
// Only run under stable to avoid the unstable overload mismatch.
#[cfg(not(js_sys_unstable_apis))]
#[wasm_bindgen_test]
async fn spawn_local_nested() {
    let (ta, mut ra) = oneshot::channel::<u32>();
    let (ts, rs) = oneshot::channel::<u32>();
    let (tx, rx) = oneshot::channel::<u32>();
    let promise = Promise::resolve(&JsValue::null());

    spawn_local(async move {
        let inbetween = Closure::wrap(Box::new(move |_| {
            assert_eq!(
                ra.try_recv().unwrap(),
                None,
                "Nested task should not have run yet"
            );
        }) as Box<dyn FnMut(JsValue)>);
        let inbetween = promise.then(&inbetween);
        spawn_local(async {
            ta.send(0xdead).unwrap();
            ts.send(0xbeaf).unwrap();
        });
        JsFuture::from(inbetween).await.unwrap();
        assert_eq!(
            rs.await.unwrap(),
            0xbeaf,
            "Nested task should run eventually"
        );
        tx.send(42).unwrap();
    });

    assert_eq!(rx.await.unwrap(), 42);
}

#[wasm_bindgen_test]
async fn spawn_local_err_no_exception() {
    let (tx, rx) = oneshot::channel::<u32>();
    spawn_local(async {});
    spawn_local(async {
        tx.send(42).unwrap();
    });
    assert_eq!(rx.await.unwrap(), 42);
}

// Heterogeneous `Promise::all_tuple` — the tuple method resolves a
// tuple of `Promise<T_i>` into a typed `ArrayTuple<(T_1, T_2, ...)>`.
#[wasm_bindgen_test]
async fn all_tuple_two() {
    use js_sys::{JsString, Number};

    let p1 = Promise::resolve(&Number::from(1));
    let p2 = Promise::resolve(&JsString::from("hello"));
    let (a, b) = Promise::all_tuple((p1, p2)).await.unwrap().into_tuple();
    assert_eq!(a.value_of(), 1.0);
    assert_eq!(b, "hello");
}

#[wasm_bindgen_test]
async fn all_tuple_three() {
    use js_sys::Number;

    let p1 = Promise::resolve(&Number::from(1));
    let p2 = Promise::resolve(&Number::from(2));
    let p3 = Promise::resolve(&Number::from(3));
    let (a, b, c) = Promise::all_tuple((p1, p2, p3)).await.unwrap().into_tuple();
    assert_eq!(a.value_of(), 1.0);
    assert_eq!(b.value_of(), 2.0);
    assert_eq!(c.value_of(), 3.0);
}

#[wasm_bindgen_test]
async fn all_tuple_single() {
    use js_sys::Number;

    let p1 = Promise::resolve(&Number::from(42));
    let (a,) = Promise::all_tuple((p1,)).await.unwrap().into_tuple();
    assert_eq!(a.value_of(), 42.0);
}

// Rejection propagation: `Promise::all_tuple` rejects with the first
// rejection, matching `Promise.all` semantics.
#[wasm_bindgen_test]
async fn all_tuple_rejects_on_first_failure() {
    use js_sys::{JsString, Number};

    let p1 = Promise::resolve(&Number::from(1));
    let p2 = Promise::<JsString>::reject_typed(&JsValue::from("fail"));
    let err = Promise::all_tuple((p1, p2)).await.unwrap_err();
    assert_eq!(err, "fail");
}

// Mixing a Rust `Future` with a `Promise` is handled at the call site via
// `future_to_promise_typed` — explicit spawning, no trait magic.
#[wasm_bindgen_test]
async fn all_tuple_accepts_future_via_future_to_promise_typed() {
    use js_sys::{futures::future_to_promise_typed, JsString, Number};

    let p1 = Promise::resolve(&Number::from(7));
    let p2 = future_to_promise_typed(async { Ok(JsString::from("world")) });
    let (a, b) = Promise::all_tuple((p1, p2)).await.unwrap().into_tuple();
    assert_eq!(a.value_of(), 7.0);
    assert_eq!(b, "world");
}

// Heterogeneous `Promise::all_settled_tuple` — never rejects early; every
// slot settles and is reflected by a `PromiseState<T_i>` in the result.
#[wasm_bindgen_test]
async fn all_settled_tuple_mixed() {
    use js_sys::{JsString, Number};

    let p1 = Promise::resolve(&Number::from(1));
    let p2 = Promise::<JsString>::reject_typed(&JsValue::from("err"));
    let results = Promise::all_settled_tuple((p1, p2)).await.unwrap();
    let (s1, s2) = results.into_tuple();
    assert!(s1.is_fulfilled());
    assert_eq!(s1.get_value().unwrap().value_of(), 1.0);
    assert!(s2.is_rejected());
    assert_eq!(s2.get_reason().unwrap(), "err");
}

// `Promise::all_tuple` also accepts an `ArrayTuple<(Promise<T_1>, ...)>`
// directly, without first unpacking it into a Rust tuple. Same semantics,
// same destructuring.
#[wasm_bindgen_test]
async fn all_tuple_accepts_array_tuple() {
    use js_sys::{ArrayTuple, JsString, Number, Promise};

    let p1 = Promise::resolve(&Number::from(1));
    let p2 = Promise::resolve(&JsString::from("hello"));
    let tuple: ArrayTuple<(Promise<Number>, Promise<JsString>)> = (p1, p2).into();
    let (a, b) = Promise::all_tuple(tuple).await.unwrap().into_tuple();
    assert_eq!(a.value_of(), 1.0);
    assert_eq!(b, "hello");
}

#[wasm_bindgen_test]
async fn all_settled_tuple_accepts_array_tuple() {
    use js_sys::{ArrayTuple, JsString, Number, Promise};

    let p1 = Promise::resolve(&Number::from(1));
    let p2 = Promise::<JsString>::reject_typed(&JsValue::from("err"));
    let tuple: ArrayTuple<(Promise<Number>, Promise<JsString>)> = (p1, p2).into();
    let results = Promise::all_settled_tuple(tuple).await.unwrap();
    let (s1, s2) = results.into_tuple();
    assert!(s1.is_fulfilled());
    assert_eq!(s1.get_value().unwrap().value_of(), 1.0);
    assert!(s2.is_rejected());
    assert_eq!(s2.get_reason().unwrap(), "err");
}

// `PromiseState<T>` converts to `Result<T, JsValue>` directly, matching the
// `allSettled` spec invariant that exactly one of `value` / `reason` is
// populated per slot.
#[wasm_bindgen_test]
async fn promise_state_into_result() {
    use js_sys::{JsString, Number, Promise};

    let p1 = Promise::resolve(&Number::from(1));
    let p2 = Promise::<JsString>::reject_typed(&JsValue::from("err"));
    let results = Promise::all_settled_tuple((p1, p2)).await.unwrap();
    let (s1, s2) = results.into_tuple();

    let r1: Result<Number, JsValue> = s1.into();
    let r2: Result<JsString, JsValue> = s2.into();
    assert_eq!(r1.unwrap().value_of(), 1.0);
    assert_eq!(r2.unwrap_err(), "err");
}

// Atomics / multithread-specific tests
#[cfg(target_feature = "atomics")]
use std::future::Future;
#[cfg(target_feature = "atomics")]
use std::pin::Pin;
#[cfg(target_feature = "atomics")]
use std::task::{Context, Poll};

#[cfg(target_feature = "atomics")]
#[wasm_bindgen(module = "/tests/wait_async_mock.js")]
extern "C" {
    #[wasm_bindgen(js_name = installNotifyOnlyWaitAsyncMock)]
    fn install_wait_async_mock() -> JsValue;

    #[wasm_bindgen(js_name = restoreWaitAsyncMock)]
    fn restore_wait_async_mock(original: &JsValue);
}

#[cfg(target_feature = "atomics")]
struct WaitAsyncMockGuard {
    original: JsValue,
}

#[cfg(target_feature = "atomics")]
impl Drop for WaitAsyncMockGuard {
    fn drop(&mut self) {
        restore_wait_async_mock(&self.original);
    }
}

#[cfg(target_feature = "atomics")]
#[derive(Default)]
struct PendingThenReady {
    polled: bool,
}

#[cfg(target_feature = "atomics")]
impl Future for PendingThenReady {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.polled {
            Poll::Ready(())
        } else {
            self.polled = true;
            Poll::Pending
        }
    }
}

// Reproduces a race condition where the waitAsync promise resolves without
// first transitioning the task state back to AWAKE. Without the fix this
// panics inside `Task::run` because it observes the `SLEEPING` state on entry.
#[cfg(target_feature = "atomics")]
#[wasm_bindgen_test(async)]
async fn wait_async_promise_callback_runs_without_wake() {
    let _guard = WaitAsyncMockGuard {
        original: install_wait_async_mock(),
    };

    let (done_tx, done_rx) = oneshot::channel::<()>();
    spawn_local(async move {
        PendingThenReady::default().await;
        done_tx.send(()).ok();
    });

    done_rx.await.expect("task finished");
}

// JsStream (requires futures-core-03-stream feature)
#[cfg(feature = "futures-core-03-stream")]
#[wasm_bindgen_test]
async fn can_use_an_async_iterable_as_stream() {
    use futures_lite::stream::StreamExt;
    use js_sys::futures::stream::JsStream;

    let async_iter = js_sys::Function::new_no_args(
        "return async function*() {
            yield 42;
            yield 24;
        }()",
    )
    .call0(&JsValue::undefined())
    .unwrap()
    .unchecked_into::<js_sys::AsyncIterator>();

    let mut stream = JsStream::from(async_iter);
    assert_eq!(stream.next().await, Some(Ok(JsValue::from(42))));
    assert_eq!(stream.next().await, Some(Ok(JsValue::from(24))));
    assert_eq!(stream.next().await, None);
}

// The rejection type is an unchecked cast like the fulfilled type.
#[wasm_bindgen_test]
async fn typed_promise_await_reject() {
    use js_sys::{Number, TypeError};
    use wasm_bindgen::JsCast;
    let p: Promise<Number, TypeError> =
        Promise::<JsValue>::reject(&TypeError::new("t").into()).unchecked_into();
    let e: TypeError = p.await.unwrap_err();
    assert_eq!(e.message(), "t");
}

// A rejection converts through `From<JsValue>`, so a Rust error type can
// inspect the arbitrary value JS rejected with.
#[derive(Debug, PartialEq)]
struct Rejected(String);

impl From<JsValue> for Rejected {
    fn from(value: JsValue) -> Self {
        use wasm_bindgen::JsCast;
        match value.dyn_into::<js_sys::Error>() {
            Ok(e) => Rejected(e.message().into()),
            Err(other) => Rejected(format!("{other:?}")),
        }
    }
}

#[wasm_bindgen_test]
async fn typed_promise_await_reject_from_js_value() {
    use js_sys::{Number, TypeError};
    use wasm_bindgen::JsCast;
    let p: Promise<Number, Rejected> =
        Promise::<JsValue>::reject(&TypeError::new("t").into()).unchecked_into();
    assert_eq!(p.await.unwrap_err(), Rejected("t".into()));
    let p: Promise<Number, Rejected> = Promise::<JsValue>::reject(&5.into()).unchecked_into();
    assert_eq!(p.await.unwrap_err(), Rejected("JsValue(5)".into()));
}

// A typed `JsFuture` is `UnwindSafe`, as `future_to_promise` requires under
// panic=unwind.
#[allow(dead_code)]
fn typed_js_future_is_unwind_safe() {
    fn assert_unwind_safe<F: std::panic::UnwindSafe>() {}
    assert_unwind_safe::<JsFuture<js_sys::Number, js_sys::TypeError>>();
}

#[wasm_bindgen_test]
async fn typed_promise_resolve_validation_error_rejects_future() {
    use wasm_bindgen::JsCast;
    let p: Promise<u32> = Promise::<JsValue>::resolve(&JsValue::from_str("oops")).unchecked_into();
    let err = JsFuture::from(p)
        .await
        .expect_err("validation throw in resolve callback must settle as Err");
    assert!(err.is_instance_of::<js_sys::Error>());
}

#[wasm_bindgen_test]
async fn js_future_from_trusted_resolves() {
    use wasm_bindgen::JsCast;
    let p: Promise<u32> = Promise::<JsValue>::resolve(&JsValue::from(42)).unchecked_into();
    let val = unsafe { JsFuture::from_trusted(p) }.await.unwrap();
    assert_eq!(val, 42);
}
