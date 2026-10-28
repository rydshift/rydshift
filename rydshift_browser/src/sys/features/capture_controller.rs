// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `CaptureController`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CaptureController {
    _detected: (),
}

impl CaptureController {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_global = "CaptureController"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaptureController.getSupportedZoomLevels`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.getSupportedZoomLevels`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CaptureControllerGetSupportedZoomLevels {
    _detected: (),
}

impl CaptureControllerGetSupportedZoomLevels {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "CaptureController.getSupportedZoomLevels")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaptureController.zoomLevel`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.zoomLevel`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CaptureControllerZoomLevel {
    _detected: (),
}

impl CaptureControllerZoomLevel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "CaptureController.zoomLevel"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaptureController.increaseZoomLevel`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.increaseZoomLevel`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CaptureControllerIncreaseZoomLevel {
    _detected: (),
}

impl CaptureControllerIncreaseZoomLevel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "CaptureController.increaseZoomLevel")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaptureController.decreaseZoomLevel`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.decreaseZoomLevel`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CaptureControllerDecreaseZoomLevel {
    _detected: (),
}

impl CaptureControllerDecreaseZoomLevel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "CaptureController.decreaseZoomLevel")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaptureController.resetZoomLevel`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.resetZoomLevel`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CaptureControllerResetZoomLevel {
    _detected: (),
}

impl CaptureControllerResetZoomLevel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "CaptureController.resetZoomLevel")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaptureController.onzoomlevelchange`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.zoomlevelchange_event`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CaptureControllerOnzoomlevelchange {
    _detected: (),
}

impl CaptureControllerOnzoomlevelchange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "CaptureController.onzoomlevelchange")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaptureController.forwardWheel`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.forwardWheel`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CaptureControllerForwardWheel {
    _detected: (),
}

impl CaptureControllerForwardWheel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "CaptureController.forwardWheel")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ScreenOrientation.lock`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ScreenOrientation.lock`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ScreenOrientationLock {
    _detected: (),
}

impl ScreenOrientationLock {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "ScreenOrientation.lock"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ScreenOrientation.unlock`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ScreenOrientation.unlock`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ScreenOrientationUnlock {
    _detected: (),
}

impl ScreenOrientationUnlock {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "ScreenOrientation.unlock"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WakeLock`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WakeLock`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WakeLock {
    _detected: (),
}

impl WakeLock {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_global = "WakeLock"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
