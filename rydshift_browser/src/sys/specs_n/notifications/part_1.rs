// What `notifications` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Notification {
    /// `Notification.onerror`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.error_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onerror"))]
    pub fn onerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `Notification.onerror`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.error_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onerror"))]
    pub fn set_onerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Notification.onclose`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.close_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onclose"))]
    pub fn onclose(&self) -> JsValue {
        match self.absent {}
    }

    /// `Notification.onclose`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.close_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onclose"))]
    pub fn set_onclose(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Notification.title`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.title`).
    #[cfg_attr(rydshift, rydshift::host(getter = "title"))]
    pub fn title(&self, feature: crate::features::NotificationTitle) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `Notification.dir`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.dir`).
    #[cfg_attr(rydshift, rydshift::host(getter = "dir"))]
    pub fn dir(&self, feature: crate::features::NotificationDir) -> NotificationDirection {
        let _ = feature;
        match self.absent {}
    }

    /// `Notification.lang`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.lang`).
    #[cfg_attr(rydshift, rydshift::host(getter = "lang"))]
    pub fn lang(&self, feature: crate::features::NotificationLang) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `Notification.body`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Notification.body`).
    #[cfg_attr(rydshift, rydshift::host(getter = "body"))]
    pub fn body(&self, feature: crate::features::NotificationBody) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `Notification.navigate`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.Notification.navigate`).
    #[cfg_attr(rydshift, rydshift::host(getter = "navigate"))]
    pub fn navigate(&self, feature: crate::features::NotificationNavigate) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `Notification.tag`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Notification.tag`).
    #[cfg_attr(rydshift, rydshift::host(getter = "tag"))]
    pub fn tag(&self, feature: crate::features::NotificationTag) -> String {
        let _ = feature;
        match self.absent {}
    }
}
