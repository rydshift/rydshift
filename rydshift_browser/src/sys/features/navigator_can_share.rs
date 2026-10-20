// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Navigator.canShare`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigator.canShare`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorCanShare {
    _detected: (),
}

impl NavigatorCanShare {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.canShare"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.windowControlsOverlay`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.windowControlsOverlay`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorWindowControlsOverlay {
    _detected: (),
}

impl NavigatorWindowControlsOverlay {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Navigator.windowControlsOverlay")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.xr`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.xr`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorXr {
    _detected: (),
}

impl NavigatorXr {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.xr"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.cpuPerformance`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.cpuPerformance`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorCpuPerformance {
    _detected: (),
}

impl NavigatorCpuPerformance {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.cpuPerformance"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.wakeLock`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigator.wakeLock`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorWakeLock {
    _detected: (),
}

impl NavigatorWakeLock {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.wakeLock"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.virtualKeyboard`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.virtualKeyboard`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorVirtualKeyboard {
    _detected: (),
}

impl NavigatorVirtualKeyboard {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.virtualKeyboard"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.getBattery`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.getBattery`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorGetBattery {
    _detected: (),
}

impl NavigatorGetBattery {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.getBattery"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.managed`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.managed`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorManaged {
    _detected: (),
}

impl NavigatorManaged {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.managed"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.hid`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.hid`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorHid {
    _detected: (),
}

impl NavigatorHid {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.hid"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.ink`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.ink`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorInk {
    _detected: (),
}

impl NavigatorInk {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.ink"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigatorLogin`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.NavigatorLogin`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorLogin {
    _detected: (),
}

impl NavigatorLogin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NavigatorLogin"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.vibrate`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.vibrate`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorVibrate {
    _detected: (),
}

impl NavigatorVibrate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.vibrate"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
