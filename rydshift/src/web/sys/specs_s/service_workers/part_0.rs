// What `service-workers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.caches`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "caches", throws))]
    pub fn caches(&self) -> Result<CacheStorage, JsError> {
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.serviceWorker`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "serviceWorker"))]
    pub fn service_worker(&self) -> ServiceWorkerContainer {
        match self.absent {}
    }
}

impl WorkerGlobalScope {
    /// `WorkerGlobalScope.caches`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "caches", throws))]
    pub fn caches(&self) -> Result<CacheStorage, JsError> {
        match self.absent {}
    }
}

impl WorkerNavigator {
    /// `WorkerNavigator.serviceWorker`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WorkerNavigator.serviceWorker`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "serviceWorker"))]
    pub fn service_worker(
        &self,
        feature: crate::web::sys::features::WorkerNavigatorServiceWorker,
    ) -> ServiceWorkerContainer {
        let _ = feature;
        match self.absent {}
    }
}

/// `ServiceWorker`: [MDN](https://developer.mozilla.org/docs/Web/API/ServiceWorker).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ServiceWorker"))]
pub struct ServiceWorker {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for ServiceWorker {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for ServiceWorker {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ServiceWorker {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ServiceWorker {}

impl Handle for ServiceWorker {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ServiceWorker {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ServiceWorker"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ServiceWorker {
    /// `ServiceWorker.scriptURL`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scriptURL"))]
    pub fn script_url(&self) -> String {
        match self.absent {}
    }

    /// `ServiceWorker.state`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "state"))]
    pub fn state(&self) -> ServiceWorkerState {
        match self.absent {}
    }

    /// `ServiceWorker.postMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "postMessage", throws))]
    pub fn post_message_with_any_and_object_sequence(
        &self,
        message: &JsValue,
        transfer: &[JsValue],
    ) -> Result<(), ServiceWorkerPostMessageError> {
        let _ = (message, transfer);
        match self.absent {}
    }

    /// `ServiceWorker.postMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "postMessage", throws))]
    pub fn post_message_with_any(
        &self,
        message: &JsValue,
    ) -> Result<(), ServiceWorkerPostMessageError> {
        let _ = message;
        match self.absent {}
    }

    /// `ServiceWorker.postMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "postMessage", throws))]
    pub fn post_message_with_any_and_structured_serialize_options(
        &self,
        message: &JsValue,
        options: &StructuredSerializeOptions,
    ) -> Result<(), ServiceWorkerPostMessageError> {
        let _ = (message, options);
        match self.absent {}
    }

    /// `ServiceWorker.onstatechange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onstatechange"))]
    pub fn onstatechange(&self) -> JsValue {
        match self.absent {}
    }

    /// `ServiceWorker.onstatechange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onstatechange"))]
    pub fn set_onstatechange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `ServiceWorkerRegistration`: [MDN](https://developer.mozilla.org/docs/Web/API/ServiceWorkerRegistration).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ServiceWorkerRegistration"))]
pub struct ServiceWorkerRegistration {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for ServiceWorkerRegistration {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for ServiceWorkerRegistration {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ServiceWorkerRegistration {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ServiceWorkerRegistration {}

impl Handle for ServiceWorkerRegistration {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ServiceWorkerRegistration {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "ServiceWorkerRegistration")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
