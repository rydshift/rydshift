// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Window.onpagereveal`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Window.pagereveal_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowOnpagereveal {
    _detected: (),
}

impl WindowOnpagereveal {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Window.onpagereveal"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.onpageswap`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.pageswap_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowOnpageswap {
    _detected: (),
}

impl WindowOnpageswap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Window.onpageswap"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.scheduler`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.scheduler`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowScheduler {
    _detected: (),
}

impl WindowScheduler {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Window.scheduler"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.trustedTypes`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.trustedTypes`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowTrustedTypes {
    _detected: (),
}

impl WindowTrustedTypes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Window.trustedTypes"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.pushManager`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.Window.pushManager`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowPushManager {
    _detected: (),
}

impl WindowPushManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Window.pushManager"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Location.ancestorOrigins`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Location.ancestorOrigins`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LocationAncestorOrigins {
    _detected: (),
}

impl LocationAncestorOrigins {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Location.ancestorOrigins")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigation`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Navigation {
    _detected: (),
}

impl Navigation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "Navigation"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigationActivation`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationActivation`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigationActivation {
    _detected: (),
}

impl NavigationActivation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "NavigationActivation"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigationHistoryEntry`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationHistoryEntry`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigationHistoryEntry {
    _detected: (),
}

impl NavigationHistoryEntry {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "NavigationHistoryEntry"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigationTransition`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationTransition`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigationTransition {
    _detected: (),
}

impl NavigationTransition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "NavigationTransition"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigationTransition.to`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NavigationTransition.to`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigationTransitionTo {
    _detected: (),
}

impl NavigationTransitionTo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "NavigationTransition.to")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
