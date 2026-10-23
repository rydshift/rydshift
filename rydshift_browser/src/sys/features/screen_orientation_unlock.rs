// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `ScreenOrientation.unlock`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ScreenOrientation.unlock`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ScreenOrientationUnlock {
    _detected: (),
}

impl ScreenOrientationUnlock {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ScreenOrientation.unlock"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WakeLock`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WakeLock`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WakeLock {
    _detected: (),
}

impl WakeLock {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "WakeLock"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WakeLockSentinel`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WakeLockSentinel`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WakeLockSentinel {
    _detected: (),
}

impl WakeLockSentinel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "WakeLockSentinel"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WakeLockSentinel.released`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WakeLockSentinel.released`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WakeLockSentinelReleased {
    _detected: (),
}

impl WakeLockSentinelReleased {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "WakeLockSentinel.released"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ScrollTimeline`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ScrollTimeline`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ScrollTimeline {
    _detected: (),
}

impl ScrollTimeline {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ScrollTimeline"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ViewTimeline`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ViewTimeline`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ViewTimeline {
    _detected: (),
}

impl ViewTimeline {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ViewTimeline"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FragmentDirective`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FragmentDirective`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FragmentDirective {
    _detected: (),
}

impl FragmentDirective {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "FragmentDirective"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Selection.direction`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Selection.direction`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SelectionDirection {
    _detected: (),
}

impl SelectionDirection {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Selection.direction"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Selection.getComposedRanges`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Selection.getComposedRanges`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SelectionGetComposedRanges {
    _detected: (),
}

impl SelectionGetComposedRanges {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Selection.getComposedRanges")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Serial`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Serial`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Serial {
    _detected: (),
}

impl Serial {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Serial"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SerialPort`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SerialPort`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SerialPort {
    _detected: (),
}

impl SerialPort {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "SerialPort"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
