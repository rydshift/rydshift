// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `WorkerGlobalScope.trustedTypes`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.trustedTypes`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerGlobalScopeTrustedTypes {
    _detected: (),
}

impl WorkerGlobalScopeTrustedTypes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WorkerGlobalScope.trustedTypes")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DedicatedWorkerGlobalScope.onrtctransform`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DedicatedWorkerGlobalScope.rtctransform_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DedicatedWorkerGlobalScopeOnrtctransform {
    _detected: (),
}

impl DedicatedWorkerGlobalScopeOnrtctransform {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "DedicatedWorkerGlobalScope.onrtctransform")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SharedWorkerGlobalScope`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SharedWorkerGlobalScope`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SharedWorkerGlobalScope {
    _detected: (),
}

impl SharedWorkerGlobalScope {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "SharedWorkerGlobalScope")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Worker.onmessageerror`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Worker.messageerror_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerOnmessageerror {
    _detected: (),
}

impl WorkerOnmessageerror {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Worker.onmessageerror"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SharedWorker`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SharedWorker`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SharedWorker {
    _detected: (),
}

impl SharedWorker {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "SharedWorker"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerNavigator.hid`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WorkerNavigator.hid`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerNavigatorHid {
    _detected: (),
}

impl WorkerNavigatorHid {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "WorkerNavigator.hid"))]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerNavigator.permissions`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WorkerNavigator.permissions`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerNavigatorPermissions {
    _detected: (),
}

impl WorkerNavigatorPermissions {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WorkerNavigator.permissions")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerNavigator.serial`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.WorkerNavigator.serial`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerNavigatorSerial {
    _detected: (),
}

impl WorkerNavigatorSerial {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "WorkerNavigator.serial"))]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerNavigator.serviceWorker`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WorkerNavigator.serviceWorker`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerNavigatorServiceWorker {
    _detected: (),
}

impl WorkerNavigatorServiceWorker {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WorkerNavigator.serviceWorker")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerNavigator.deviceMemory`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WorkerNavigator.deviceMemory`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerNavigatorDeviceMemory {
    _detected: (),
}

impl WorkerNavigatorDeviceMemory {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WorkerNavigator.deviceMemory")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}
