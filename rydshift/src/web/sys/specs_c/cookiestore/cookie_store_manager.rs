// What `cookiestore` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CookieStoreManager`: [MDN](https://developer.mozilla.org/docs/Web/API/CookieStoreManager).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CookieStoreManager`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CookieStoreManager"))]
pub struct CookieStoreManager {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for CookieStoreManager {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CookieStoreManager {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CookieStoreManager {}

impl Handle for CookieStoreManager {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CookieStoreManager {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CookieStoreManager"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CookieStoreManager {
    /// `CookieStoreManager.subscribe`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CookieStoreManager.subscribe`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "subscribe", throws, promise))]
    pub fn subscribe(
        &self,
        subscriptions: &[CookieStoreGetOptions],
    ) -> Promised<Result<(), JsError>> {
        let _ = subscriptions;
        match self.absent {}
    }

    /// `CookieStoreManager.getSubscriptions`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CookieStoreManager.getSubscriptions`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getSubscriptions", promise))]
    pub fn get_subscriptions(&self) -> Promised<Vec<CookieStoreGetOptions>> {
        match self.absent {}
    }

    /// `CookieStoreManager.unsubscribe`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CookieStoreManager.unsubscribe`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "unsubscribe", throws, promise))]
    pub fn unsubscribe(
        &self,
        subscriptions: &[CookieStoreGetOptions],
    ) -> Promised<Result<(), JsError>> {
        let _ = subscriptions;
        match self.absent {}
    }
}

/// `CookieChangeEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/CookieChangeEvent).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieChangeEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CookieChangeEvent"))]
pub struct CookieChangeEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for CookieChangeEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for CookieChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CookieChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CookieChangeEvent {}

impl Handle for CookieChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CookieChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CookieChangeEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CookieChangeEvent {
    /// `new CookieChangeEvent(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieChangeEvent.CookieChangeEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "CookieChangeEvent", throws)
    )]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::CookieChangeEvent,
        type_: &str,
    ) -> Result<CookieChangeEvent, JsError> {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new CookieChangeEvent(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieChangeEvent.CookieChangeEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "CookieChangeEvent", throws)
    )]
    pub fn new_with_event_init_dict(
        scope: &Window,
        feature: crate::web::sys::features::CookieChangeEvent,
        type_: &str,
        event_init_dict: &CookieChangeEventInit,
    ) -> Result<CookieChangeEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `CookieChangeEvent.changed`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieChangeEvent.changed`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "changed"))]
    pub fn changed(&self) -> Vec<CookieListItem> {
        match self.absent {}
    }

    /// `CookieChangeEvent.deleted`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieChangeEvent.deleted`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "deleted"))]
    pub fn deleted(&self) -> Vec<CookieListItem> {
        match self.absent {}
    }
}
