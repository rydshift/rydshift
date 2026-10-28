// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Navigator.canShare`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigator.canShare`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorCanShare {
    _detected: (),
}

impl NavigatorCanShare {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Navigator.canShare"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.requestMIDIAccess`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Navigator.requestMIDIAccess`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorRequestMidiAccess {
    _detected: (),
}

impl NavigatorRequestMidiAccess {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Navigator.requestMIDIAccess")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.xr`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.xr`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorXr {
    _detected: (),
}

impl NavigatorXr {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Navigator.xr"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.windowControlsOverlay`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.windowControlsOverlay`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorWindowControlsOverlay {
    _detected: (),
}

impl NavigatorWindowControlsOverlay {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Navigator.windowControlsOverlay")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.setAppBadge`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Navigator.setAppBadge`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorSetAppBadge {
    _detected: (),
}

impl NavigatorSetAppBadge {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Navigator.setAppBadge"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.clearAppBadge`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Navigator.clearAppBadge`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorClearAppBadge {
    _detected: (),
}

impl NavigatorClearAppBadge {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Navigator.clearAppBadge")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.deviceMemory`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.deviceMemory`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorDeviceMemory {
    _detected: (),
}

impl NavigatorDeviceMemory {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Navigator.deviceMemory"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.globalPrivacyControl`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.Navigator.globalPrivacyControl`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorGlobalPrivacyControl {
    _detected: (),
}

impl NavigatorGlobalPrivacyControl {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Navigator.globalPrivacyControl")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.taintEnabled`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.Navigator.taintEnabled`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorTaintEnabled {
    _detected: (),
}

impl NavigatorTaintEnabled {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Navigator.taintEnabled"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.oscpu`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.Navigator.oscpu`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorOscpu {
    _detected: (),
}

impl NavigatorOscpu {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Navigator.oscpu"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.registerProtocolHandler`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Navigator.registerProtocolHandler`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorRegisterProtocolHandler {
    _detected: (),
}

impl NavigatorRegisterProtocolHandler {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Navigator.registerProtocolHandler")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
