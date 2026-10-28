// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Notification.icon`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Notification.icon`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationIcon {
    _detected: (),
}

impl NotificationIcon {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "Notification.icon"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Notification.badge`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Notification.badge`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationBadge {
    _detected: (),
}

impl NotificationBadge {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "Notification.badge"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Notification.vibrate`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Notification.vibrate`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationVibrate {
    _detected: (),
}

impl NotificationVibrate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "Notification.vibrate"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Notification.timestamp`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Notification.timestamp`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationTimestamp {
    _detected: (),
}

impl NotificationTimestamp {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "Notification.timestamp"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Notification.renotify`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Notification.renotify`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationRenotify {
    _detected: (),
}

impl NotificationRenotify {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "Notification.renotify"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Notification.silent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.silent`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationSilent {
    _detected: (),
}

impl NotificationSilent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "Notification.silent"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Notification.requireInteraction`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Notification.requireInteraction`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationRequireInteraction {
    _detected: (),
}

impl NotificationRequireInteraction {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "Notification.requireInteraction")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Notification.data`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.data`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationData {
    _detected: (),
}

impl NotificationData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "Notification.data"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Notification.actions`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Notification.actions`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationActions {
    _detected: (),
}

impl NotificationActions {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "Notification.actions"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NotificationEvent.notification`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.NotificationEvent.notification`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationEventNotification {
    _detected: (),
}

impl NotificationEventNotification {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "NotificationEvent.notification")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NotificationEvent.action`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.NotificationEvent.action`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationEventAction {
    _detected: (),
}

impl NotificationEventAction {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "NotificationEvent.action"))]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}
