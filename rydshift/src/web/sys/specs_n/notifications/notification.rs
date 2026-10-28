// What `notifications` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Notification`: [MDN](https://developer.mozilla.org/docs/Web/API/Notification).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Notification"))]
pub struct Notification {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for Notification {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for Notification {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Notification {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Notification {}

impl Handle for Notification {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Notification {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Notification"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Notification {
    /// `new Notification(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.Notification`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Notification", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::Notification,
        title: &str,
    ) -> Result<Notification, JsError> {
        let _ = (feature, title);
        match scope.absent {}
    }

    /// `new Notification(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.Notification`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Notification", throws))]
    pub fn new_with_options(
        scope: &Global,
        feature: crate::web::sys::features::Notification,
        title: &str,
        options: &NotificationOptions,
    ) -> Result<Notification, JsError> {
        let _ = (feature, title, options);
        match scope.absent {}
    }

    /// `Notification.permission`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.permission_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_getter = "Notification.permission")
    )]
    pub fn permission(
        scope: &Global,
        feature: crate::web::sys::features::NotificationPermission,
    ) -> NotificationPermission {
        let _ = feature;
        match scope.absent {}
    }

    /// `Notification.requestPermission`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.requestPermission_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "Notification.requestPermission", throws, promise)
    )]
    pub fn request_permission(
        scope: &Global,
        feature: crate::web::sys::features::NotificationRequestPermission,
    ) -> Option<Promised<Result<NotificationPermission, JsError>>> {
        let _ = feature;
        match scope.absent {}
    }

    /// `Notification.requestPermission`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.requestPermission_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "Notification.requestPermission", throws, promise)
    )]
    pub fn request_permission_with_deprecated_callback(
        scope: &Global,
        feature: crate::web::sys::features::NotificationRequestPermission,
        deprecated_callback: &JsFunction,
    ) -> Option<Promised<Result<NotificationPermission, JsError>>> {
        let _ = (feature, deprecated_callback);
        match scope.absent {}
    }

    /// `Notification.maxActions`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Notification.maxActions_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_getter = "Notification.maxActions")
    )]
    pub fn max_actions(
        scope: &Global,
        feature: crate::web::sys::features::NotificationMaxActions,
    ) -> u32 {
        let _ = feature;
        match scope.absent {}
    }

    /// `Notification.onclick`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.click_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onclick"))]
    pub fn onclick(&self) -> JsValue {
        match self.absent {}
    }

    /// `Notification.onclick`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.click_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onclick"))]
    pub fn set_onclick(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Notification.onshow`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.show_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onshow"))]
    pub fn onshow(&self) -> JsValue {
        match self.absent {}
    }

    /// `Notification.onshow`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.show_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onshow"))]
    pub fn set_onshow(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
