// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Window.pushManager`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.Window.pushManager`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowPushManager {
    _detected: (),
}

impl WindowPushManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.pushManager"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Location.ancestorOrigins`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Location.ancestorOrigins`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LocationAncestorOrigins {
    _detected: (),
}

impl LocationAncestorOrigins {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Location.ancestorOrigins"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigation`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Navigation {
    _detected: (),
}

impl Navigation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Navigation"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigationActivation`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationActivation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigationActivation {
    _detected: (),
}

impl NavigationActivation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NavigationActivation"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigationHistoryEntry`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationHistoryEntry`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigationHistoryEntry {
    _detected: (),
}

impl NavigationHistoryEntry {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NavigationHistoryEntry"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigationTransition`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationTransition`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigationTransition {
    _detected: (),
}

impl NavigationTransition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NavigationTransition"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigationTransition.to`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NavigationTransition.to`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigationTransitionTo {
    _detected: (),
}

impl NavigationTransitionTo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "NavigationTransition.to"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigationTransition.committed`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.NavigationTransition.committed`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigationTransitionCommitted {
    _detected: (),
}

impl NavigationTransitionCommitted {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "NavigationTransition.committed")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigateEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigateEvent {
    _detected: (),
}

impl NavigateEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NavigateEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigateEvent.canIntercept`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.canIntercept`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigateEventCanIntercept {
    _detected: (),
}

impl NavigateEventCanIntercept {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "NavigateEvent.canIntercept"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigateEvent.hasUAVisualTransition`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.hasUAVisualTransition`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigateEventHasUaVisualTransition {
    _detected: (),
}

impl NavigateEventHasUaVisualTransition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "NavigateEvent.hasUAVisualTransition")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
