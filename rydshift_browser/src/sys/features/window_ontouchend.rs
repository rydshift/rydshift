// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Window.ontouchend`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchend_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowOntouchend {
    _detected: (),
}

impl WindowOntouchend {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.ontouchend"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.ontouchmove`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchmove_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowOntouchmove {
    _detected: (),
}

impl WindowOntouchmove {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.ontouchmove"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.ontouchcancel`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchcancel_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowOntouchcancel {
    _detected: (),
}

impl WindowOntouchcancel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.ontouchcancel"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.onbeforexrselect`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Element.beforexrselect_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowOnbeforexrselect {
    _detected: (),
}

impl WindowOnbeforexrselect {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.onbeforexrselect"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.ongamepadconnected`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepadconnected_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowOngamepadconnected {
    _detected: (),
}

impl WindowOngamepadconnected {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.ongamepadconnected"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.ongamepaddisconnected`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepaddisconnected_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowOngamepaddisconnected {
    _detected: (),
}

impl WindowOngamepaddisconnected {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Window.ongamepaddisconnected")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.onbeforeunload`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.beforeunload_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowOnbeforeunload {
    _detected: (),
}

impl WindowOnbeforeunload {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.onbeforeunload"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.onpagereveal`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Window.pagereveal_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowOnpagereveal {
    _detected: (),
}

impl WindowOnpagereveal {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.onpagereveal"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.onpageswap`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.pageswap_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowOnpageswap {
    _detected: (),
}

impl WindowOnpageswap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.onpageswap"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.scheduler`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.scheduler`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowScheduler {
    _detected: (),
}

impl WindowScheduler {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.scheduler"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.trustedTypes`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.trustedTypes`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowTrustedTypes {
    _detected: (),
}

impl WindowTrustedTypes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.trustedTypes"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
