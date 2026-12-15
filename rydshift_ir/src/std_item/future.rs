//! Future operations emitted by async desugaring.

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum FutureFunction {
    IntoFuture,
    Poll,
    PinNewUnchecked,
    GetContext,
    WakerNoop,
    /// `waker_fn`: a waker that calls a closure, which its clones share.
    WakerFn,
    ContextFromWaker,
    ContextWaker,
    /// `Context::local_waker`.
    ContextLocalWaker,
    /// `Context::ext`: the data the context was built with, or a `()` of its own, which the
    /// driver hands as the call's last argument, made a `&mut dyn Any`.
    ContextExt,
    /// `ContextBuilder::from_waker`, whose local waker is the waker.
    ContextBuilderFromWaker,
    /// `ContextBuilder::from`, of what a context holds.
    ContextBuilderFrom,
    /// `ContextBuilder::waker`, `local_waker` and `ext`: the builder with that part replaced.
    ContextBuilderWaker,
    ContextBuilderLocalWaker,
    ContextBuilderExt,
    ContextBuilderBuild,
    /// `RawWaker::new`.
    RawWakerNew,
    /// `RawWakerVTable::new`, where `&RawWakerVTable::new(…)` borrows a constant.
    RawWakerVTableNew,
    /// `RawWakerVTable::new` in the value of a static, which is a table of its own.
    RawWakerVTableOfStatic,
    /// `Waker::from_raw`.
    WakerFromRaw,
    /// `Waker::new`.
    WakerNew,
    /// `Waker::from_fn_ptr`.
    WakerFromFunction,
    WakerData,
    WakerVTable,
    WakerWillWake,
    /// `Waker::wake_by_ref`.
    WakerWake,
    /// `Waker::wake`, which takes the waker.
    WakerWakeOwned,
    BoxPin,
    /// `Pin::into_inner` and `into_inner_unchecked`: the pointer the pin holds.
    PinIntoInner,
    PinAsMut,
    /// `Pin::as_ref`, `get_ref` and `into_ref`: the shared pin of what a pin's pointer reaches.
    PinAsRef,
    ThreadYield,
    /// `future::ready`.
    Ready,
    PollIsReady,
    PollIsPending,
    PollMap,
    /// `map_ok` of a `Poll` of a `Result`, or of an `Option` of one.
    PollMapOk,
    PollMapErr,
}

impl FutureFunction {
    pub fn parse(path: &str) -> Option<Self> {
        match path {
            "core::future::into_future::IntoFuture::into_future" => Some(Self::IntoFuture),
            "core::future::future::Future::poll" => Some(Self::Poll),
            "core::pin::Pin::new_unchecked"
            | "core::pin::Pin::new"
            | "core::pin::pin_new_unchecked_in_helper" => Some(Self::PinNewUnchecked),
            "core::future::get_context" => Some(Self::GetContext),
            // A local waker is the `RawWaker` a waker is, and each of its functions the waker's.
            "core::task::wake::Waker::noop" | "core::task::wake::LocalWaker::noop" => {
                Some(Self::WakerNoop)
            }
            "core::task::wake::Context::from_waker" => Some(Self::ContextFromWaker),
            "core::task::wake::Context::waker" => Some(Self::ContextWaker),
            "core::task::wake::Context::local_waker" => Some(Self::ContextLocalWaker),
            "core::task::wake::Context::ext" => Some(Self::ContextExt),
            "core::task::wake::ContextBuilder::from_waker" => Some(Self::ContextBuilderFromWaker),
            "core::task::wake::ContextBuilder::from" => Some(Self::ContextBuilderFrom),
            "core::task::wake::ContextBuilder::waker" => Some(Self::ContextBuilderWaker),
            "core::task::wake::ContextBuilder::local_waker" => Some(Self::ContextBuilderLocalWaker),
            "core::task::wake::ContextBuilder::ext" => Some(Self::ContextBuilderExt),
            "core::task::wake::ContextBuilder::build" => Some(Self::ContextBuilderBuild),
            "core::task::wake::Waker::wake_by_ref"
            | "core::task::wake::LocalWaker::wake_by_ref" => Some(Self::WakerWake),
            "core::task::wake::Waker::wake" | "core::task::wake::LocalWaker::wake" => {
                Some(Self::WakerWakeOwned)
            }
            "alloc::task::waker_fn" | "alloc::task::local_waker_fn" => Some(Self::WakerFn),
            "core::task::wake::RawWaker::new" => Some(Self::RawWakerNew),
            "core::task::wake::RawWakerVTable::new" => Some(Self::RawWakerVTableNew),
            "core::task::wake::Waker::from_raw" | "core::task::wake::LocalWaker::from_raw" => {
                Some(Self::WakerFromRaw)
            }
            "core::task::wake::Waker::new" | "core::task::wake::LocalWaker::new" => {
                Some(Self::WakerNew)
            }
            "core::task::wake::Waker::from_fn_ptr"
            | "core::task::wake::LocalWaker::from_fn_ptr" => Some(Self::WakerFromFunction),
            "core::task::wake::Waker::data" | "core::task::wake::LocalWaker::data" => {
                Some(Self::WakerData)
            }
            "core::task::wake::Waker::vtable" | "core::task::wake::LocalWaker::vtable" => {
                Some(Self::WakerVTable)
            }
            "core::task::wake::Waker::will_wake" | "core::task::wake::LocalWaker::will_wake" => {
                Some(Self::WakerWillWake)
            }
            "alloc::boxed::Box::pin" => Some(Self::BoxPin),
            "core::pin::Pin::into_inner" | "core::pin::Pin::into_inner_unchecked" => {
                Some(Self::PinIntoInner)
            }
            "core::pin::Pin::as_mut"
            | "core::pin::Pin::get_mut"
            | "core::pin::Pin::get_unchecked_mut" => Some(Self::PinAsMut),
            "core::pin::Pin::as_ref" | "core::pin::Pin::get_ref" | "core::pin::Pin::into_ref" => {
                Some(Self::PinAsRef)
            }
            "std::thread::functions::yield_now" => Some(Self::ThreadYield),
            "core::future::ready::ready" => Some(Self::Ready),
            "core::task::poll::Poll::is_ready" => Some(Self::PollIsReady),
            "core::task::poll::Poll::is_pending" => Some(Self::PollIsPending),
            "core::task::poll::Poll::map" => Some(Self::PollMap),
            "core::task::poll::Poll::map_ok" => Some(Self::PollMapOk),
            "core::task::poll::Poll::map_err" => Some(Self::PollMapErr),
            _ => None,
        }
    }
}
