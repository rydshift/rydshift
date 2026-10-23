// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `TaskSignal`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskSignal`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TaskSignal {
    _detected: (),
}

impl TaskSignal {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "TaskSignal"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TaskSignal.any`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskSignal.any_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TaskSignalAny {
    _detected: (),
}

impl TaskSignalAny {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "TaskSignal.any"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaptureController`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CaptureController {
    _detected: (),
}

impl CaptureController {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CaptureController"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaptureController.getSupportedZoomLevels`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.getSupportedZoomLevels`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CaptureControllerGetSupportedZoomLevels {
    _detected: (),
}

impl CaptureControllerGetSupportedZoomLevels {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CaptureController.getSupportedZoomLevels")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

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

/// Proof that the scope has `ScreenOrientation.lock`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ScreenOrientation.lock`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ScreenOrientationLock {
    _detected: (),
}

impl ScreenOrientationLock {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ScreenOrientation.lock"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
