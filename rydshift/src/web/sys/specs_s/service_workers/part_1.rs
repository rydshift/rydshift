// What `service-workers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ServiceWorkerRegistration {
    /// `ServiceWorkerRegistration.installing`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "installing"))]
    pub fn installing(&self) -> Option<ServiceWorker> {
        match self.absent {}
    }

    /// `ServiceWorkerRegistration.waiting`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "waiting"))]
    pub fn waiting(&self) -> Option<ServiceWorker> {
        match self.absent {}
    }

    /// `ServiceWorkerRegistration.active`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "active"))]
    pub fn active(&self) -> Option<ServiceWorker> {
        match self.absent {}
    }

    /// `ServiceWorkerRegistration.navigationPreload`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "navigationPreload"))]
    pub fn navigation_preload(&self) -> NavigationPreloadManager {
        match self.absent {}
    }

    /// `ServiceWorkerRegistration.scope`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scope"))]
    pub fn scope(&self) -> String {
        match self.absent {}
    }

    /// `ServiceWorkerRegistration.updateViaCache`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "updateViaCache", throws))]
    pub fn update_via_cache(&self) -> Result<ServiceWorkerUpdateViaCache, JsError> {
        match self.absent {}
    }

    /// `ServiceWorkerRegistration.update`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "update", throws, promise))]
    pub fn update(&self) -> Promised<Result<ServiceWorkerRegistration, JsError>> {
        match self.absent {}
    }

    /// `ServiceWorkerRegistration.unregister`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "unregister", throws, promise))]
    pub fn unregister(&self) -> Promised<Result<bool, JsError>> {
        match self.absent {}
    }

    /// `ServiceWorkerRegistration.onupdatefound`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onupdatefound"))]
    pub fn onupdatefound(&self) -> JsValue {
        match self.absent {}
    }

    /// `ServiceWorkerRegistration.onupdatefound`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onupdatefound"))]
    pub fn set_onupdatefound(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `ServiceWorkerContainer`: [MDN](https://developer.mozilla.org/docs/Web/API/ServiceWorkerContainer).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ServiceWorkerContainer"))]
pub struct ServiceWorkerContainer {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for ServiceWorkerContainer {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for ServiceWorkerContainer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ServiceWorkerContainer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ServiceWorkerContainer {}

impl Handle for ServiceWorkerContainer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ServiceWorkerContainer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ServiceWorkerContainer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ServiceWorkerContainer {
    /// `ServiceWorkerContainer.controller`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "controller"))]
    pub fn controller(&self) -> Option<ServiceWorker> {
        match self.absent {}
    }

    /// `ServiceWorkerContainer.ready`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ready", promise))]
    pub fn ready(&self) -> Promised<ServiceWorkerRegistration> {
        match self.absent {}
    }

    /// `ServiceWorkerContainer.register`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "register", throws, promise))]
    pub fn register(
        &self,
        script_url: TrustedScriptUrlOrString,
    ) -> Promised<Result<ServiceWorkerRegistration, JsError>> {
        let _ = script_url;
        match self.absent {}
    }

    /// `ServiceWorkerContainer.register`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "register", throws, promise))]
    pub fn register_with_options(
        &self,
        script_url: TrustedScriptUrlOrString,
        options: &RegistrationOptions,
    ) -> Promised<Result<ServiceWorkerRegistration, JsError>> {
        let _ = (script_url, options);
        match self.absent {}
    }

    /// `ServiceWorkerContainer.getRegistration`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getRegistration", throws, promise)
    )]
    pub fn get_registration(&self) -> Promised<Result<Option<ServiceWorkerRegistration>, JsError>> {
        match self.absent {}
    }

    /// `ServiceWorkerContainer.getRegistration`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getRegistration", throws, promise)
    )]
    pub fn get_registration_with_client_url(
        &self,
        client_url: &str,
    ) -> Promised<Result<Option<ServiceWorkerRegistration>, JsError>> {
        let _ = client_url;
        match self.absent {}
    }

    /// `ServiceWorkerContainer.getRegistrations`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getRegistrations", promise))]
    pub fn get_registrations(&self) -> Promised<Vec<ServiceWorkerRegistration>> {
        match self.absent {}
    }

    /// `ServiceWorkerContainer.startMessages`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "startMessages"))]
    pub fn start_messages(&self) {
        match self.absent {}
    }

    /// `ServiceWorkerContainer.oncontrollerchange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oncontrollerchange"))]
    pub fn oncontrollerchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `ServiceWorkerContainer.oncontrollerchange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oncontrollerchange"))]
    pub fn set_oncontrollerchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
