//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Navigator, Window};

/// Proof that the scope has `Navigator.adAuctionComponents`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.adAuctionComponents`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorAdAuctionComponents {
    _detected: (),
}

impl NavigatorAdAuctionComponents {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Navigator.adAuctionComponents")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.share`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigator.share`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorShare {
    _detected: (),
}

impl NavigatorShare {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.share"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.canShare`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigator.canShare`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorCanShare {
    _detected: (),
}

impl NavigatorCanShare {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.canShare"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.windowControlsOverlay`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.windowControlsOverlay`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorWindowControlsOverlay {
    _detected: (),
}

impl NavigatorWindowControlsOverlay {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Navigator.windowControlsOverlay")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.xr`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.xr`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorXr {
    _detected: (),
}

impl NavigatorXr {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.xr"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.cpuPerformance`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.cpuPerformance`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorCpuPerformance {
    _detected: (),
}

impl NavigatorCpuPerformance {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.cpuPerformance"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.wakeLock`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigator.wakeLock`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorWakeLock {
    _detected: (),
}

impl NavigatorWakeLock {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.wakeLock"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.virtualKeyboard`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.virtualKeyboard`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorVirtualKeyboard {
    _detected: (),
}

impl NavigatorVirtualKeyboard {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.virtualKeyboard"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.getBattery`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.getBattery`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorGetBattery {
    _detected: (),
}

impl NavigatorGetBattery {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.getBattery"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.managed`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.managed`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorManaged {
    _detected: (),
}

impl NavigatorManaged {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.managed"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.hid`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.hid`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorHid {
    _detected: (),
}

impl NavigatorHid {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.hid"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.ink`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.ink`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorInk {
    _detected: (),
}

impl NavigatorInk {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.ink"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigatorLogin`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.NavigatorLogin`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorLogin {
    _detected: (),
}

impl NavigatorLogin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NavigatorLogin"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.vibrate`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.vibrate`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorVibrate {
    _detected: (),
}

impl NavigatorVibrate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.vibrate"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.getAutoplayPolicy`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.Navigator.getAutoplayPolicy`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorGetAutoplayPolicy {
    _detected: (),
}

impl NavigatorGetAutoplayPolicy {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Navigator.getAutoplayPolicy")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.gpu`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Navigator.gpu`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorGpu {
    _detected: (),
}

impl NavigatorGpu {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.gpu"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.globalPrivacyControl`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.Navigator.globalPrivacyControl`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorGlobalPrivacyControl {
    _detected: (),
}

impl NavigatorGlobalPrivacyControl {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Navigator.globalPrivacyControl")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
