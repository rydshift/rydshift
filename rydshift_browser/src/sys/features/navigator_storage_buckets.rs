// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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

/// Proof that the scope has `Navigator.userAgentData`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.userAgentData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorUserAgentData {
    _detected: (),
}

impl NavigatorUserAgentData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.userAgentData"))]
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

/// Proof that the scope has `PluginArray`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PluginArray`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PluginArray {
    _detected: (),
}

impl PluginArray {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PluginArray"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PluginArray.item`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PluginArray.item`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PluginArrayItem {
    _detected: (),
}

impl PluginArrayItem {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PluginArray.item"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PluginArray.namedItem`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PluginArray.namedItem`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PluginArrayNamedItem {
    _detected: (),
}

impl PluginArrayNamedItem {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PluginArray.namedItem"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MimeTypeArray`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MimeTypeArray`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MimeTypeArray {
    _detected: (),
}

impl MimeTypeArray {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MimeTypeArray"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MimeTypeArray.item`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MimeTypeArray.item`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MimeTypeArrayItem {
    _detected: (),
}

impl MimeTypeArrayItem {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MimeTypeArray.item"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MimeTypeArray.namedItem`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MimeTypeArray.namedItem`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MimeTypeArrayNamedItem {
    _detected: (),
}

impl MimeTypeArrayNamedItem {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MimeTypeArray.namedItem"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Plugin`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Plugin`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Plugin {
    _detected: (),
}

impl Plugin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Plugin"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Plugin.item`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Plugin.item`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PluginItem {
    _detected: (),
}

impl PluginItem {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Plugin.item"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
