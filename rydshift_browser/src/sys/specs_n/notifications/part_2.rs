// What `notifications` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Notification {
    /// `Notification.image`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Notification.image`).
    #[cfg_attr(rydshift, rydshift::host(getter = "image"))]
    pub fn image(&self, feature: crate::features::NotificationImage) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `Notification.icon`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Notification.icon`).
    #[cfg_attr(rydshift, rydshift::host(getter = "icon"))]
    pub fn icon(&self, feature: crate::features::NotificationIcon) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `Notification.badge`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Notification.badge`).
    #[cfg_attr(rydshift, rydshift::host(getter = "badge"))]
    pub fn badge(&self, feature: crate::features::NotificationBadge) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `Notification.vibrate`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Notification.vibrate`).
    #[cfg_attr(rydshift, rydshift::host(getter = "vibrate"))]
    pub fn vibrate(&self, feature: crate::features::NotificationVibrate) -> Vec<u32> {
        let _ = feature;
        match self.absent {}
    }

    /// `Notification.timestamp`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Notification.timestamp`).
    #[cfg_attr(rydshift, rydshift::host(getter = "timestamp"))]
    pub fn timestamp(&self, feature: crate::features::NotificationTimestamp) -> u64 {
        let _ = feature;
        match self.absent {}
    }

    /// `Notification.renotify`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Notification.renotify`).
    #[cfg_attr(rydshift, rydshift::host(getter = "renotify"))]
    pub fn renotify(&self, feature: crate::features::NotificationRenotify) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `Notification.silent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.silent`).
    #[cfg_attr(rydshift, rydshift::host(getter = "silent"))]
    pub fn silent(&self, feature: crate::features::NotificationSilent) -> Option<bool> {
        let _ = feature;
        match self.absent {}
    }

    /// `Notification.requireInteraction`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Notification.requireInteraction`).
    #[cfg_attr(rydshift, rydshift::host(getter = "requireInteraction"))]
    pub fn require_interaction(
        &self,
        feature: crate::features::NotificationRequireInteraction,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `Notification.data`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.data`).
    #[cfg_attr(rydshift, rydshift::host(getter = "data"))]
    pub fn data(&self, feature: crate::features::NotificationData) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Notification.actions`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Notification.actions`).
    #[cfg_attr(rydshift, rydshift::host(getter = "actions"))]
    pub fn actions(
        &self,
        feature: crate::features::NotificationActions,
    ) -> Vec<NotificationAction> {
        let _ = feature;
        match self.absent {}
    }
}

impl Notification {
    /// `Notification.close`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.close`).
    #[cfg_attr(rydshift, rydshift::host(method = "close"))]
    pub fn close(&self) {
        match self.absent {}
    }
}

/// `NotificationEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/NotificationEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "NotificationEvent"))]
pub struct NotificationEvent {
    pub(in crate::sys) parent: ExtendableEvent,
}

impl std::ops::Deref for NotificationEvent {
    type Target = ExtendableEvent;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &ExtendableEvent {
        &self.parent
    }
}

impl Clone for NotificationEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NotificationEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NotificationEvent {}

impl Handle for NotificationEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NotificationEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "NotificationEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl NotificationEvent {
    /// `new NotificationEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "NotificationEvent", throws))]
    pub fn new(
        scope: &WorkerGlobalScope,
        type_: &str,
        event_init_dict: &NotificationEventInit,
    ) -> Result<NotificationEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `NotificationEvent.notification`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.NotificationEvent.notification`).
    #[cfg_attr(rydshift, rydshift::host(getter = "notification"))]
    pub fn notification(
        &self,
        feature: crate::features::NotificationEventNotification,
    ) -> EventTarget {
        let _ = feature;
        match self.absent {}
    }

    /// `NotificationEvent.action`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.NotificationEvent.action`).
    #[cfg_attr(rydshift, rydshift::host(getter = "action"))]
    pub fn action(&self, feature: crate::features::NotificationEventAction) -> String {
        let _ = feature;
        match self.absent {}
    }
}
