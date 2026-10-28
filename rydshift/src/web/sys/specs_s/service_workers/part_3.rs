// What `service-workers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ServiceWorkerGlobalScope {
    /// `ServiceWorkerGlobalScope.clients`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "clients"))]
    pub fn clients(&self) -> Clients {
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.registration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "registration"))]
    pub fn registration(&self) -> ServiceWorkerRegistration {
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.serviceWorker`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.serviceWorker`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "serviceWorker"))]
    pub fn service_worker(
        &self,
        feature: crate::web::sys::features::ServiceWorkerGlobalScopeServiceWorker,
    ) -> ServiceWorker {
        let _ = feature;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.skipWaiting`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "skipWaiting", throws, promise))]
    pub fn skip_waiting(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.oninstall`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oninstall"))]
    pub fn oninstall(&self) -> JsValue {
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.oninstall`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oninstall"))]
    pub fn set_oninstall(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onactivate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onactivate"))]
    pub fn onactivate(&self) -> JsValue {
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onactivate`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onactivate"))]
    pub fn set_onactivate(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onfetch`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onfetch"))]
    pub fn onfetch(&self) -> JsValue {
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onfetch`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onfetch"))]
    pub fn set_onfetch(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl ServiceWorkerGlobalScope {
    /// `ServiceWorkerGlobalScope.onmessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmessage"))]
    pub fn onmessage(&self) -> JsValue {
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onmessage`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmessage"))]
    pub fn set_onmessage(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onmessageerror`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.messageerror_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmessageerror"))]
    pub fn onmessageerror(
        &self,
        feature: crate::web::sys::features::ServiceWorkerGlobalScopeOnmessageerror,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onmessageerror`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.messageerror_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmessageerror"))]
    pub fn set_onmessageerror(
        &self,
        feature: crate::web::sys::features::ServiceWorkerGlobalScopeOnmessageerror,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `Client`: [MDN](https://developer.mozilla.org/docs/Web/API/Client).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Client"))]
pub struct Client {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Client {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Client {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Client {}

impl Handle for Client {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Client {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Client"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
