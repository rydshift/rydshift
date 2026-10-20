//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Location, Window};

/// Proof that the scope has `Window.orientation`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.orientation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowOrientation {
    _detected: (),
}

impl WindowOrientation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.orientation"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.fetchLater`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.fetchLater`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowFetchLater {
    _detected: (),
}

impl WindowFetchLater {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.fetchLater"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.external`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.external`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowExternal {
    _detected: (),
}

impl WindowExternal {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.external"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.requestIdleCallback`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.requestIdleCallback`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowRequestIdleCallback {
    _detected: (),
}

impl WindowRequestIdleCallback {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.requestIdleCallback"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.cancelIdleCallback`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.cancelIdleCallback`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowCancelIdleCallback {
    _detected: (),
}

impl WindowCancelIdleCallback {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.cancelIdleCallback"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.devicePixelRatio`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.devicePixelRatio`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowDevicePixelRatio {
    _detected: (),
}

impl WindowDevicePixelRatio {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.devicePixelRatio"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.queryLocalFonts`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.queryLocalFonts`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowQueryLocalFonts {
    _detected: (),
}

impl WindowQueryLocalFonts {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.queryLocalFonts"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.launchQueue`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.launchQueue`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowLaunchQueue {
    _detected: (),
}

impl WindowLaunchQueue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.launchQueue"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.pushManager`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.Window.pushManager`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowPushManager {
    _detected: (),
}

impl WindowPushManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.pushManager"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.trustedTypes`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.trustedTypes`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowTrustedTypes {
    _detected: (),
}

impl WindowTrustedTypes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.trustedTypes"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.scheduler`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.scheduler`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowScheduler {
    _detected: (),
}

impl WindowScheduler {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.scheduler"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Location.ancestorOrigins`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Location.ancestorOrigins`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct LocationAncestorOrigins {
    _detected: (),
}

impl LocationAncestorOrigins {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Location.ancestorOrigins"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigation`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct Navigation {
    _detected: (),
}

impl Navigation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Navigation"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigationActivation`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationActivation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigationActivation {
    _detected: (),
}

impl NavigationActivation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NavigationActivation"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigationHistoryEntry`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationHistoryEntry`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigationHistoryEntry {
    _detected: (),
}

impl NavigationHistoryEntry {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NavigationHistoryEntry"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigationTransition`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationTransition`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigationTransition {
    _detected: (),
}

impl NavigationTransition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NavigationTransition"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigationTransition.to`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NavigationTransition.to`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigationTransitionTo {
    _detected: (),
}

impl NavigationTransitionTo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "NavigationTransition.to"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
