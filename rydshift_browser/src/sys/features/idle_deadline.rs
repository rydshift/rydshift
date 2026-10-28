// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `IdleDeadline`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.IdleDeadline`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IdleDeadline {
    _detected: (),
}

impl IdleDeadline {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_global = "IdleDeadline"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ResizeObserverEntry.devicePixelContentBoxSize`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ResizeObserverEntry.devicePixelContentBoxSize`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ResizeObserverEntryDevicePixelContentBoxSize {
    _detected: (),
}

impl ResizeObserverEntryDevicePixelContentBoxSize {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "ResizeObserverEntry.devicePixelContentBoxSize")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceResourceTiming.deliveryType`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.deliveryType`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceResourceTimingDeliveryType {
    _detected: (),
}

impl PerformanceResourceTimingDeliveryType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "PerformanceResourceTiming.deliveryType")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceResourceTiming.finalResponseHeadersStart`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.finalResponseHeadersStart`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceResourceTimingFinalResponseHeadersStart {
    _detected: (),
}

impl PerformanceResourceTimingFinalResponseHeadersStart {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "PerformanceResourceTiming.finalResponseHeadersStart")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceResourceTiming.firstInterimResponseStart`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.firstInterimResponseStart`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceResourceTimingFirstInterimResponseStart {
    _detected: (),
}

impl PerformanceResourceTimingFirstInterimResponseStart {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "PerformanceResourceTiming.firstInterimResponseStart")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceResourceTiming.workerRouterEvaluationStart`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.workerRouterEvaluationStart`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceResourceTimingWorkerRouterEvaluationStart {
    _detected: (),
}

impl PerformanceResourceTimingWorkerRouterEvaluationStart {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "PerformanceResourceTiming.workerRouterEvaluationStart")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceResourceTiming.workerCacheLookupStart`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.workerCacheLookupStart`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceResourceTimingWorkerCacheLookupStart {
    _detected: (),
}

impl PerformanceResourceTimingWorkerCacheLookupStart {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "PerformanceResourceTiming.workerCacheLookupStart")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceResourceTiming.workerMatchedRouterSource`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.workerMatchedRouterSource`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceResourceTimingWorkerMatchedRouterSource {
    _detected: (),
}

impl PerformanceResourceTimingWorkerMatchedRouterSource {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "PerformanceResourceTiming.workerMatchedRouterSource")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceResourceTiming.workerFinalRouterSource`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.workerFinalRouterSource`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceResourceTimingWorkerFinalRouterSource {
    _detected: (),
}

impl PerformanceResourceTimingWorkerFinalRouterSource {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "PerformanceResourceTiming.workerFinalRouterSource")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceResourceTiming.responseStatus`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.PerformanceResourceTiming.responseStatus`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceResourceTimingResponseStatus {
    _detected: (),
}

impl PerformanceResourceTimingResponseStatus {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "PerformanceResourceTiming.responseStatus")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
