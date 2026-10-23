// What `notifications` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ServiceWorkerRegistration {
    /// `ServiceWorkerRegistration.showNotification`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "showNotification", throws, promise))]
    pub fn show_notification(&self, title: &str) -> Promised<Result<(), JsError>> {
        let _ = title;
        match self.absent {}
    }

    /// `ServiceWorkerRegistration.showNotification`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "showNotification", throws, promise))]
    pub fn show_notification_with_options(
        &self,
        title: &str,
        options: &NotificationOptions,
    ) -> Promised<Result<(), JsError>> {
        let _ = (title, options);
        match self.absent {}
    }

    /// `ServiceWorkerRegistration.getNotifications`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getNotifications", throws, promise))]
    pub fn get_notifications(&self) -> Promised<Result<Vec<EventTarget>, JsError>> {
        match self.absent {}
    }

    /// `ServiceWorkerRegistration.getNotifications`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getNotifications", throws, promise))]
    pub fn get_notifications_with_filter(
        &self,
        filter: &GetNotificationOptions,
    ) -> Promised<Result<Vec<EventTarget>, JsError>> {
        let _ = filter;
        match self.absent {}
    }
}

impl ServiceWorkerGlobalScope {
    /// `ServiceWorkerGlobalScope.onnotificationclick`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.notificationclick_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onnotificationclick"))]
    pub fn onnotificationclick(
        &self,
        feature: crate::features::ServiceWorkerGlobalScopeOnnotificationclick,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onnotificationclick`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.notificationclick_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onnotificationclick"))]
    pub fn set_onnotificationclick(
        &self,
        feature: crate::features::ServiceWorkerGlobalScopeOnnotificationclick,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onnotificationclose`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.notificationclose_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onnotificationclose"))]
    pub fn onnotificationclose(
        &self,
        feature: crate::features::ServiceWorkerGlobalScopeOnnotificationclose,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onnotificationclose`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.notificationclose_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onnotificationclose"))]
    pub fn set_onnotificationclose(
        &self,
        feature: crate::features::ServiceWorkerGlobalScopeOnnotificationclose,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// The dictionary `NotificationOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct NotificationOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "dir"))]
    pub dir: Option<NotificationDirection>,
    #[cfg_attr(rydshift, rydshift::host(member = "lang"))]
    pub lang: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "body"))]
    pub body: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "navigate"))]
    pub navigate: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "tag"))]
    pub tag: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "image"))]
    pub image: Option<crate::Detected<crate::features::NotificationOptionsImage, String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "icon"))]
    pub icon: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "badge"))]
    pub badge: Option<crate::Detected<crate::features::NotificationOptionsBadge, String>>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::host(member = "vibrate"))]
    pub vibrate: Option<VibratePattern>,
    #[cfg_attr(rydshift, rydshift::host(member = "timestamp"))]
    pub timestamp: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "renotify"))]
    pub renotify: Option<crate::Detected<crate::features::NotificationOptionsRenotify, bool>>,
    #[cfg_attr(rydshift, rydshift::host(member = "silent"))]
    pub silent: Option<Option<bool>>,
    #[cfg_attr(rydshift, rydshift::host(member = "requireInteraction"))]
    pub require_interaction:
        Option<crate::Detected<crate::features::NotificationOptionsRequireInteraction, bool>>,
    #[cfg_attr(rydshift, rydshift::host(member = "data"))]
    pub data: Option<crate::Detected<crate::features::NotificationOptionsData, JsValue>>,
    #[cfg_attr(rydshift, rydshift::host(member = "actions"))]
    pub actions: Option<
        crate::Detected<crate::features::NotificationOptionsActions, Vec<NotificationAction>>,
    >,
}

/// The enumeration `NotificationPermission`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NotificationPermission {
    #[cfg_attr(rydshift, rydshift::host(value = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift::host(value = "denied"))]
    Denied,
    #[cfg_attr(rydshift, rydshift::host(value = "granted"))]
    Granted,
}

/// The enumeration `NotificationDirection`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NotificationDirection {
    #[cfg_attr(rydshift, rydshift::host(value = "auto"))]
    Auto,
    #[cfg_attr(rydshift, rydshift::host(value = "ltr"))]
    Ltr,
    #[cfg_attr(rydshift, rydshift::host(value = "rtl"))]
    Rtl,
}

/// The dictionary `NotificationAction`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct NotificationAction {
    #[cfg_attr(rydshift, rydshift::host(member = "action"))]
    pub action: String,
    #[cfg_attr(rydshift, rydshift::host(member = "title"))]
    pub title: String,
    #[cfg_attr(rydshift, rydshift::host(member = "navigate"))]
    pub navigate: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "icon"))]
    pub icon: Option<String>,
}

/// The dictionary `NotificationEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct NotificationEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "notification"))]
    pub notification: Notification,
    #[cfg_attr(rydshift, rydshift::host(member = "action"))]
    pub action: Option<String>,
}

/// The dictionary `GetNotificationOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GetNotificationOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "tag"))]
    pub tag: Option<String>,
}
