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

/// `Notification`: [MDN](https://developer.mozilla.org/docs/Web/API/Notification).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification`).
#[cfg_attr(rydshift, rydshift::host(interface = "Notification"))]
pub struct Notification {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for Notification {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for Notification {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Notification {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Notification {}

impl Handle for Notification {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Notification {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Notification"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
