//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Navigator, Window};

/// Proof that the scope has `Navigator.connection`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.connection`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorConnection {
    _detected: (),
}

impl NavigatorConnection {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.connection"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.deviceMemory`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.deviceMemory`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorDeviceMemory {
    _detected: (),
}

impl NavigatorDeviceMemory {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.deviceMemory"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.storageBuckets`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.storageBuckets`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorStorageBuckets {
    _detected: (),
}

impl NavigatorStorageBuckets {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.storageBuckets"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.taintEnabled`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.Navigator.taintEnabled`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorTaintEnabled {
    _detected: (),
}

impl NavigatorTaintEnabled {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.taintEnabled"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.oscpu`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.Navigator.oscpu`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorOscpu {
    _detected: (),
}

impl NavigatorOscpu {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.oscpu"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.registerProtocolHandler`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Navigator.registerProtocolHandler`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorRegisterProtocolHandler {
    _detected: (),
}

impl NavigatorRegisterProtocolHandler {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Navigator.registerProtocolHandler")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.unregisterProtocolHandler`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.unregisterProtocolHandler`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorUnregisterProtocolHandler {
    _detected: (),
}

impl NavigatorUnregisterProtocolHandler {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Navigator.unregisterProtocolHandler")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.cookieEnabled`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigator.cookieEnabled`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorCookieEnabled {
    _detected: (),
}

impl NavigatorCookieEnabled {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.cookieEnabled"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.setAppBadge`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Navigator.setAppBadge`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorSetAppBadge {
    _detected: (),
}

impl NavigatorSetAppBadge {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.setAppBadge"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.clearAppBadge`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Navigator.clearAppBadge`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorClearAppBadge {
    _detected: (),
}

impl NavigatorClearAppBadge {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.clearAppBadge"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.userAgentData`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.userAgentData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorUserAgentData {
    _detected: (),
}

impl NavigatorUserAgentData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.userAgentData"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PluginArray`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PluginArray`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PluginArray {
    _detected: (),
}

impl PluginArray {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PluginArray"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PluginArray.item`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PluginArray.item`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PluginArrayItem {
    _detected: (),
}

impl PluginArrayItem {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PluginArray.item"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PluginArray.namedItem`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PluginArray.namedItem`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PluginArrayNamedItem {
    _detected: (),
}

impl PluginArrayNamedItem {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PluginArray.namedItem"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MimeTypeArray`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MimeTypeArray`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MimeTypeArray {
    _detected: (),
}

impl MimeTypeArray {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MimeTypeArray"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MimeTypeArray.item`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MimeTypeArray.item`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MimeTypeArrayItem {
    _detected: (),
}

impl MimeTypeArrayItem {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MimeTypeArray.item"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MimeTypeArray.namedItem`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MimeTypeArray.namedItem`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MimeTypeArrayNamedItem {
    _detected: (),
}

impl MimeTypeArrayNamedItem {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MimeTypeArray.namedItem"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
