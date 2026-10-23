// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Worker.onmessageerror`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Worker.messageerror_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerOnmessageerror {
    _detected: (),
}

impl WorkerOnmessageerror {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Worker.onmessageerror"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SharedWorker`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SharedWorker`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SharedWorker {
    _detected: (),
}

impl SharedWorker {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "SharedWorker"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerNavigator.hid`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WorkerNavigator.hid`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerNavigatorHid {
    _detected: (),
}

impl WorkerNavigatorHid {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "WorkerNavigator.hid"))]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerNavigator.permissions`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WorkerNavigator.permissions`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerNavigatorPermissions {
    _detected: (),
}

impl WorkerNavigatorPermissions {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WorkerNavigator.permissions")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerNavigator.serial`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.WorkerNavigator.serial`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerNavigatorSerial {
    _detected: (),
}

impl WorkerNavigatorSerial {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "WorkerNavigator.serial"))]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerNavigator.serviceWorker`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WorkerNavigator.serviceWorker`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerNavigatorServiceWorker {
    _detected: (),
}

impl WorkerNavigatorServiceWorker {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WorkerNavigator.serviceWorker")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerNavigator.deviceMemory`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WorkerNavigator.deviceMemory`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerNavigatorDeviceMemory {
    _detected: (),
}

impl WorkerNavigatorDeviceMemory {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WorkerNavigator.deviceMemory")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerNavigator.globalPrivacyControl`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.WorkerNavigator.globalPrivacyControl`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerNavigatorGlobalPrivacyControl {
    _detected: (),
}

impl WorkerNavigatorGlobalPrivacyControl {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WorkerNavigator.globalPrivacyControl")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerNavigator.connection`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WorkerNavigator.connection`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerNavigatorConnection {
    _detected: (),
}

impl WorkerNavigatorConnection {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "WorkerNavigator.connection"))]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerNavigator.storageBuckets`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WorkerNavigator.storageBuckets`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerNavigatorStorageBuckets {
    _detected: (),
}

impl WorkerNavigatorStorageBuckets {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WorkerNavigator.storageBuckets")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerNavigator.userAgentData`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WorkerNavigator.userAgentData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerNavigatorUserAgentData {
    _detected: (),
}

impl WorkerNavigatorUserAgentData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WorkerNavigator.userAgentData")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}
