// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `MimeTypeArray.namedItem`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MimeTypeArray.namedItem`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MimeTypeArrayNamedItem {
    _detected: (),
}

impl MimeTypeArrayNamedItem {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MimeTypeArray.namedItem")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Plugin`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Plugin`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Plugin {
    _detected: (),
}

impl Plugin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "Plugin"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Plugin.item`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Plugin.item`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PluginItem {
    _detected: (),
}

impl PluginItem {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Plugin.item"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Plugin.namedItem`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Plugin.namedItem`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PluginNamedItem {
    _detected: (),
}

impl PluginNamedItem {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Plugin.namedItem"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MimeType`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MimeType`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MimeType {
    _detected: (),
}

impl MimeType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "MimeType"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageData.pixelFormat`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ImageData.pixelFormat`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ImageDataPixelFormat {
    _detected: (),
}

impl ImageDataPixelFormat {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "ImageData.pixelFormat"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageData.colorSpace`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageData.colorSpace`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ImageDataColorSpace {
    _detected: (),
}

impl ImageDataColorSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "ImageData.colorSpace"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerGlobalScope.onlanguagechange`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.WorkerGlobalScope.languagechange_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerGlobalScopeOnlanguagechange {
    _detected: (),
}

impl WorkerGlobalScopeOnlanguagechange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WorkerGlobalScope.onlanguagechange")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerGlobalScope.onoffline`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WorkerGlobalScope.offline_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerGlobalScopeOnoffline {
    _detected: (),
}

impl WorkerGlobalScopeOnoffline {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WorkerGlobalScope.onoffline")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerGlobalScope.ononline`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WorkerGlobalScope.online_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerGlobalScopeOnonline {
    _detected: (),
}

impl WorkerGlobalScopeOnonline {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WorkerGlobalScope.ononline")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerGlobalScope.scheduler`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.scheduler`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerGlobalScopeScheduler {
    _detected: (),
}

impl WorkerGlobalScopeScheduler {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WorkerGlobalScope.scheduler")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}
