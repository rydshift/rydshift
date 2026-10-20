// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `CaptureController.zoomLevel`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.zoomLevel`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CaptureControllerZoomLevel {
    _detected: (),
}

impl CaptureControllerZoomLevel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CaptureController.zoomLevel")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaptureController.increaseZoomLevel`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.increaseZoomLevel`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CaptureControllerIncreaseZoomLevel {
    _detected: (),
}

impl CaptureControllerIncreaseZoomLevel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CaptureController.increaseZoomLevel")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaptureController.decreaseZoomLevel`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.decreaseZoomLevel`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CaptureControllerDecreaseZoomLevel {
    _detected: (),
}

impl CaptureControllerDecreaseZoomLevel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CaptureController.decreaseZoomLevel")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaptureController.resetZoomLevel`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.resetZoomLevel`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CaptureControllerResetZoomLevel {
    _detected: (),
}

impl CaptureControllerResetZoomLevel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CaptureController.resetZoomLevel")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaptureController.onzoomlevelchange`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.zoomlevelchange_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CaptureControllerOnzoomlevelchange {
    _detected: (),
}

impl CaptureControllerOnzoomlevelchange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CaptureController.onzoomlevelchange")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaptureController.forwardWheel`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.forwardWheel`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CaptureControllerForwardWheel {
    _detected: (),
}

impl CaptureControllerForwardWheel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CaptureController.forwardWheel")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceNavigationTiming.criticalCHRestart`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceNavigationTiming.criticalCHRestart`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceNavigationTimingCriticalChRestart {
    _detected: (),
}

impl PerformanceNavigationTimingCriticalChRestart {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceNavigationTiming.criticalCHRestart")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceNavigationTiming.notRestoredReasons`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceNavigationTiming.notRestoredReasons`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceNavigationTimingNotRestoredReasons {
    _detected: (),
}

impl PerformanceNavigationTimingNotRestoredReasons {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceNavigationTiming.notRestoredReasons")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceNavigationTiming.confidence`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceNavigationTiming.confidence`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceNavigationTimingConfidence {
    _detected: (),
}

impl PerformanceNavigationTimingConfidence {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceNavigationTiming.confidence")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceNavigationTiming.activationStart`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceNavigationTiming.activationStart`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceNavigationTimingActivationStart {
    _detected: (),
}

impl PerformanceNavigationTimingActivationStart {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceNavigationTiming.activationStart")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceTimingConfidence`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceTimingConfidence`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceTimingConfidence {
    _detected: (),
}

impl PerformanceTimingConfidence {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "PerformanceTimingConfidence")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
