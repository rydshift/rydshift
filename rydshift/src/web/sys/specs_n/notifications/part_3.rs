// What `notifications` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ServiceWorkerRegistration {
    /// `ServiceWorkerRegistration.showNotification`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "showNotification", throws, promise)
    )]
    pub fn show_notification(&self, title: &str) -> Promised<Result<(), JsError>> {
        let _ = title;
        match self.absent {}
    }

    /// `ServiceWorkerRegistration.showNotification`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "showNotification", throws, promise)
    )]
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
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getNotifications", throws, promise)
    )]
    pub fn get_notifications(&self) -> Promised<Result<Vec<EventTarget>, JsError>> {
        match self.absent {}
    }

    /// `ServiceWorkerRegistration.getNotifications`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getNotifications", throws, promise)
    )]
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
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onnotificationclick"))]
    pub fn onnotificationclick(
        &self,
        feature: crate::web::sys::features::ServiceWorkerGlobalScopeOnnotificationclick,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onnotificationclick`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.notificationclick_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onnotificationclick"))]
    pub fn set_onnotificationclick(
        &self,
        feature: crate::web::sys::features::ServiceWorkerGlobalScopeOnnotificationclick,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onnotificationclose`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.notificationclose_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onnotificationclose"))]
    pub fn onnotificationclose(
        &self,
        feature: crate::web::sys::features::ServiceWorkerGlobalScopeOnnotificationclose,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onnotificationclose`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.notificationclose_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onnotificationclose"))]
    pub fn set_onnotificationclose(
        &self,
        feature: crate::web::sys::features::ServiceWorkerGlobalScopeOnnotificationclose,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// The dictionary `NotificationOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct NotificationOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "dir"))]
    pub dir: Option<NotificationDirection>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "lang"))]
    pub lang: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "body"))]
    pub body: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "navigate"))]
    pub navigate: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "tag"))]
    pub tag: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "image"))]
    pub image: Option<
        crate::web::host::Detected<crate::web::sys::features::NotificationOptionsImage, String>,
    >,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "icon"))]
    pub icon: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "badge"))]
    pub badge: Option<
        crate::web::host::Detected<crate::web::sys::features::NotificationOptionsBadge, String>,
    >,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift_tool::web(member = "vibrate"))]
    pub vibrate: Option<VibratePattern>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "timestamp"))]
    pub timestamp: Option<u64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "renotify"))]
    pub renotify: Option<
        crate::web::host::Detected<crate::web::sys::features::NotificationOptionsRenotify, bool>,
    >,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "silent"))]
    pub silent: Option<Option<bool>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "requireInteraction"))]
    pub require_interaction: Option<
        crate::web::host::Detected<
            crate::web::sys::features::NotificationOptionsRequireInteraction,
            bool,
        >,
    >,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "data"))]
    pub data: Option<
        crate::web::host::Detected<crate::web::sys::features::NotificationOptionsData, JsValue>,
    >,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "actions"))]
    pub actions: Option<
        crate::web::host::Detected<
            crate::web::sys::features::NotificationOptionsActions,
            Vec<NotificationAction>,
        >,
    >,
}

/// The enumeration `NotificationPermission`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NotificationPermission {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "denied"))]
    Denied,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "granted"))]
    Granted,
}

/// The enumeration `NotificationDirection`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NotificationDirection {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "auto"))]
    Auto,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "ltr"))]
    Ltr,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rtl"))]
    Rtl,
}

/// The dictionary `NotificationAction`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct NotificationAction {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "action"))]
    pub action: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "title"))]
    pub title: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "navigate"))]
    pub navigate: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "icon"))]
    pub icon: Option<String>,
}

/// The dictionary `NotificationEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct NotificationEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "notification"))]
    pub notification: Notification,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "action"))]
    pub action: Option<String>,
}
