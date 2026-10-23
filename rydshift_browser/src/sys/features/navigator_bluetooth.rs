// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Navigator.bluetooth`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.bluetooth`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorBluetooth {
    _detected: (),
}

impl NavigatorBluetooth {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.bluetooth"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.contacts`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.contacts`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorContacts {
    _detected: (),
}

impl NavigatorContacts {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.contacts"))]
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

/// Proof that the scope has `Navigator.devicePosture`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.devicePosture`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorDevicePosture {
    _detected: (),
}

impl NavigatorDevicePosture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.devicePosture"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.deprecatedReplaceInURN`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.deprecatedReplaceInURN`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorDeprecatedReplaceInUrn {
    _detected: (),
}

impl NavigatorDeprecatedReplaceInUrn {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Navigator.deprecatedReplaceInURN")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.adAuctionComponents`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.adAuctionComponents`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorAdAuctionComponents {
    _detected: (),
}

impl NavigatorAdAuctionComponents {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Navigator.adAuctionComponents")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.getInstalledRelatedApps`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.getInstalledRelatedApps`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorGetInstalledRelatedApps {
    _detected: (),
}

impl NavigatorGetInstalledRelatedApps {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Navigator.getInstalledRelatedApps")
    )]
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

/// Proof that the scope has `Navigator.scheduling`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.scheduling`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorScheduling {
    _detected: (),
}

impl NavigatorScheduling {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.scheduling"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.keyboard`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.keyboard`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorKeyboard {
    _detected: (),
}

impl NavigatorKeyboard {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.keyboard"))]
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
