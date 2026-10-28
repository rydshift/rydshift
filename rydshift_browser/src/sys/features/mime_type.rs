// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `MimeType`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MimeType`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MimeType {
    _detected: (),
}

impl MimeType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_global = "MimeType"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageData.pixelFormat`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ImageData.pixelFormat`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ImageDataPixelFormat {
    _detected: (),
}

impl ImageDataPixelFormat {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "ImageData.pixelFormat"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageData.colorSpace`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageData.colorSpace`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ImageDataColorSpace {
    _detected: (),
}

impl ImageDataColorSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "ImageData.colorSpace"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerGlobalScope.onlanguagechange`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.WorkerGlobalScope.languagechange_event`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerGlobalScopeOnlanguagechange {
    _detected: (),
}

impl WorkerGlobalScopeOnlanguagechange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "WorkerGlobalScope.onlanguagechange")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerGlobalScope.onoffline`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WorkerGlobalScope.offline_event`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerGlobalScopeOnoffline {
    _detected: (),
}

impl WorkerGlobalScopeOnoffline {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "WorkerGlobalScope.onoffline"))]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerGlobalScope.ononline`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WorkerGlobalScope.online_event`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerGlobalScopeOnonline {
    _detected: (),
}

impl WorkerGlobalScopeOnonline {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "WorkerGlobalScope.ononline"))]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerGlobalScope.scheduler`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.scheduler`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerGlobalScopeScheduler {
    _detected: (),
}

impl WorkerGlobalScopeScheduler {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "WorkerGlobalScope.scheduler"))]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerGlobalScope.trustedTypes`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.trustedTypes`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerGlobalScopeTrustedTypes {
    _detected: (),
}

impl WorkerGlobalScopeTrustedTypes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "WorkerGlobalScope.trustedTypes")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DedicatedWorkerGlobalScope.onrtctransform`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DedicatedWorkerGlobalScope.rtctransform_event`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DedicatedWorkerGlobalScopeOnrtctransform {
    _detected: (),
}

impl DedicatedWorkerGlobalScopeOnrtctransform {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "DedicatedWorkerGlobalScope.onrtctransform")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SharedWorkerGlobalScope`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SharedWorkerGlobalScope`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SharedWorkerGlobalScope {
    _detected: (),
}

impl SharedWorkerGlobalScope {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_global = "SharedWorkerGlobalScope"))]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Worker.onmessageerror`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Worker.messageerror_event`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerOnmessageerror {
    _detected: (),
}

impl WorkerOnmessageerror {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "Worker.onmessageerror"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
