// What `service-workers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ServiceWorkerContainer {
    /// `ServiceWorkerContainer.onmessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmessage"))]
    pub fn onmessage(&self) -> JsValue {
        match self.absent {}
    }

    /// `ServiceWorkerContainer.onmessage`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmessage"))]
    pub fn set_onmessage(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `ServiceWorkerContainer.onmessageerror`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmessageerror"))]
    pub fn onmessageerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `ServiceWorkerContainer.onmessageerror`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmessageerror"))]
    pub fn set_onmessageerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `NavigationPreloadManager`: [MDN](https://developer.mozilla.org/docs/Web/API/NavigationPreloadManager).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "NavigationPreloadManager"))]
pub struct NavigationPreloadManager {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for NavigationPreloadManager {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NavigationPreloadManager {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NavigationPreloadManager {}

impl Handle for NavigationPreloadManager {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NavigationPreloadManager {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "NavigationPreloadManager"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl NavigationPreloadManager {
    /// `NavigationPreloadManager.enable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "enable", throws, promise))]
    pub fn enable(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `NavigationPreloadManager.disable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "disable", throws, promise))]
    pub fn disable(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `NavigationPreloadManager.setHeaderValue`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "setHeaderValue", throws, promise)
    )]
    pub fn set_header_value(&self, value: &str) -> Promised<Result<(), JsError>> {
        let _ = value;
        match self.absent {}
    }

    /// `NavigationPreloadManager.getState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getState", promise))]
    pub fn get_state(&self) -> Promised<NavigationPreloadState> {
        match self.absent {}
    }
}

/// `ServiceWorkerGlobalScope`: [MDN](https://developer.mozilla.org/docs/Web/API/ServiceWorkerGlobalScope).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ServiceWorkerGlobalScope"))]
pub struct ServiceWorkerGlobalScope {
    pub(in crate::web::sys) parent: WorkerGlobalScope,
}

impl std::ops::Deref for ServiceWorkerGlobalScope {
    type Target = WorkerGlobalScope;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &WorkerGlobalScope {
        &self.parent
    }
}

impl Clone for ServiceWorkerGlobalScope {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ServiceWorkerGlobalScope {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ServiceWorkerGlobalScope {}

impl Handle for ServiceWorkerGlobalScope {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ServiceWorkerGlobalScope {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ServiceWorkerGlobalScope"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
