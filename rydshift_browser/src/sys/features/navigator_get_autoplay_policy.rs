// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Navigator.getAutoplayPolicy`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.Navigator.getAutoplayPolicy`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorGetAutoplayPolicy {
    _detected: (),
}

impl NavigatorGetAutoplayPolicy {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Navigator.getAutoplayPolicy")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.gpu`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Navigator.gpu`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorGpu {
    _detected: (),
}

impl NavigatorGpu {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.gpu"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.globalPrivacyControl`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.Navigator.globalPrivacyControl`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorGlobalPrivacyControl {
    _detected: (),
}

impl NavigatorGlobalPrivacyControl {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Navigator.globalPrivacyControl")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.connection`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.connection`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorConnection {
    _detected: (),
}

impl NavigatorConnection {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.connection"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.deviceMemory`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.deviceMemory`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorDeviceMemory {
    _detected: (),
}

impl NavigatorDeviceMemory {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.deviceMemory"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.storageBuckets`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.storageBuckets`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorStorageBuckets {
    _detected: (),
}

impl NavigatorStorageBuckets {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.storageBuckets"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.taintEnabled`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.Navigator.taintEnabled`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorTaintEnabled {
    _detected: (),
}

impl NavigatorTaintEnabled {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.taintEnabled"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.oscpu`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.Navigator.oscpu`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorOscpu {
    _detected: (),
}

impl NavigatorOscpu {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.oscpu"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.registerProtocolHandler`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Navigator.registerProtocolHandler`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorRegisterProtocolHandler {
    _detected: (),
}

impl NavigatorRegisterProtocolHandler {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Navigator.registerProtocolHandler")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.unregisterProtocolHandler`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.unregisterProtocolHandler`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorUnregisterProtocolHandler {
    _detected: (),
}

impl NavigatorUnregisterProtocolHandler {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Navigator.unregisterProtocolHandler")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.cookieEnabled`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigator.cookieEnabled`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorCookieEnabled {
    _detected: (),
}

impl NavigatorCookieEnabled {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.cookieEnabled"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.setAppBadge`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Navigator.setAppBadge`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorSetAppBadge {
    _detected: (),
}

impl NavigatorSetAppBadge {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.setAppBadge"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
