// What `cookiestore` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `ExtendableCookieChangeEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/ExtendableCookieChangeEvent).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ExtendableCookieChangeEvent`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "ExtendableCookieChangeEvent")
)]
pub struct ExtendableCookieChangeEvent {
    pub(in crate::web::sys) parent: ExtendableEvent,
}

impl std::ops::Deref for ExtendableCookieChangeEvent {
    type Target = ExtendableEvent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &ExtendableEvent {
        &self.parent
    }
}

impl Clone for ExtendableCookieChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ExtendableCookieChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ExtendableCookieChangeEvent {}

impl Handle for ExtendableCookieChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ExtendableCookieChangeEvent {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "ExtendableCookieChangeEvent")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ExtendableCookieChangeEvent {
    /// `new ExtendableCookieChangeEvent(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ExtendableCookieChangeEvent.ExtendableCookieChangeEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "ExtendableCookieChangeEvent", throws)
    )]
    pub fn new(
        scope: &WorkerGlobalScope,
        feature: crate::web::sys::features::ExtendableCookieChangeEvent,
        type_: &str,
    ) -> Result<ExtendableCookieChangeEvent, JsError> {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new ExtendableCookieChangeEvent(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ExtendableCookieChangeEvent.ExtendableCookieChangeEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "ExtendableCookieChangeEvent", throws)
    )]
    pub fn new_with_event_init_dict(
        scope: &WorkerGlobalScope,
        feature: crate::web::sys::features::ExtendableCookieChangeEvent,
        type_: &str,
        event_init_dict: &ExtendableCookieChangeEventInit,
    ) -> Result<ExtendableCookieChangeEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `ExtendableCookieChangeEvent.changed`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ExtendableCookieChangeEvent.changed`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "changed"))]
    pub fn changed(&self) -> Vec<CookieListItem> {
        match self.absent {}
    }

    /// `ExtendableCookieChangeEvent.deleted`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ExtendableCookieChangeEvent.deleted`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "deleted"))]
    pub fn deleted(&self) -> Vec<CookieListItem> {
        match self.absent {}
    }
}

impl Window {
    /// `Window.cookieStore`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.cookieStore`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cookieStore"))]
    pub fn cookie_store(
        &self,
        feature: crate::web::sys::features::WindowCookieStore,
    ) -> CookieStore {
        let _ = feature;
        match self.absent {}
    }
}

impl ServiceWorkerRegistration {
    /// `ServiceWorkerRegistration.cookies`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.cookies`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cookies"))]
    pub fn cookies(
        &self,
        feature: crate::web::sys::features::ServiceWorkerRegistrationCookies,
    ) -> CookieStoreManager {
        let _ = feature;
        match self.absent {}
    }
}

impl ServiceWorkerGlobalScope {
    /// `ServiceWorkerGlobalScope.cookieStore`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.cookieStore`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cookieStore"))]
    pub fn cookie_store(
        &self,
        feature: crate::web::sys::features::ServiceWorkerGlobalScopeCookieStore,
    ) -> CookieStore {
        let _ = feature;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.oncookiechange`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.cookiechange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oncookiechange"))]
    pub fn oncookiechange(
        &self,
        feature: crate::web::sys::features::ServiceWorkerGlobalScopeOncookiechange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.oncookiechange`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.cookiechange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oncookiechange"))]
    pub fn set_oncookiechange(
        &self,
        feature: crate::web::sys::features::ServiceWorkerGlobalScopeOncookiechange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// The dictionary `CookieListItem`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct CookieListItem {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "name"))]
    pub name: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "value"))]
    pub value: Option<String>,
}

/// The dictionary `CookieStoreGetOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct CookieStoreGetOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "name"))]
    pub name: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "url"))]
    pub url: Option<String>,
}
