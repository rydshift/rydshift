// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `NetworkInformation.downlinkMax`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.downlinkMax`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NetworkInformationDownlinkMax {
    _detected: (),
}

impl NetworkInformationDownlinkMax {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "NetworkInformation.downlinkMax")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NetworkInformation.saveData`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.saveData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NetworkInformationSaveData {
    _detected: (),
}

impl NetworkInformationSaveData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "NetworkInformation.saveData")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Notification`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Notification {
    _detected: (),
}

impl Notification {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Notification"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Notification.permission`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.permission_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationPermission {
    _detected: (),
}

impl NotificationPermission {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "Notification.permission"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Notification.requestPermission`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.requestPermission_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationRequestPermission {
    _detected: (),
}

impl NotificationRequestPermission {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "Notification.requestPermission")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Notification.maxActions`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Notification.maxActions_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationMaxActions {
    _detected: (),
}

impl NotificationMaxActions {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "Notification.maxActions"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Notification.title`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.title`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationTitle {
    _detected: (),
}

impl NotificationTitle {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Notification.title"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Notification.dir`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.dir`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationDir {
    _detected: (),
}

impl NotificationDir {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Notification.dir"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Notification.lang`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.lang`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationLang {
    _detected: (),
}

impl NotificationLang {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Notification.lang"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Notification.body`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.body`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationBody {
    _detected: (),
}

impl NotificationBody {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Notification.body"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
