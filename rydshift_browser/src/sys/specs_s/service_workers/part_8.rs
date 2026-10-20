// What `service-workers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CacheStorage {
    /// `CacheStorage.match`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "match", throws, promise))]
    pub fn match_(&self, request: RequestInfo) -> Promised<Result<Option<Response>, JsError>> {
        let _ = request;
        match self.absent {}
    }

    /// `CacheStorage.match`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "match", throws, promise))]
    pub fn match_with_options(
        &self,
        request: RequestInfo,
        options: &MultiCacheQueryOptions,
    ) -> Promised<Result<Option<Response>, JsError>> {
        let _ = (request, options);
        match self.absent {}
    }

    /// `CacheStorage.has`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "has", promise))]
    pub fn has(&self, cache_name: &str) -> Promised<bool> {
        let _ = cache_name;
        match self.absent {}
    }

    /// `CacheStorage.open`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "open", throws, promise))]
    pub fn open(&self, cache_name: &str) -> Promised<Result<Cache, QuotaExceededErrorException>> {
        let _ = cache_name;
        match self.absent {}
    }

    /// `CacheStorage.delete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "delete", throws, promise))]
    pub fn delete(&self, cache_name: &str) -> Promised<Result<bool, JsError>> {
        let _ = cache_name;
        match self.absent {}
    }

    /// `CacheStorage.keys`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "keys", promise))]
    pub fn keys(&self) -> Promised<Vec<String>> {
        match self.absent {}
    }
}

impl Window {
    /// `Window.caches`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "caches", throws))]
    pub fn caches(&self) -> Result<CacheStorage, JsError> {
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.serviceWorker`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "serviceWorker"))]
    pub fn service_worker(&self) -> ServiceWorkerContainer {
        match self.absent {}
    }
}

impl WorkerGlobalScope {
    /// `WorkerGlobalScope.caches`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "caches", throws))]
    pub fn caches(&self) -> Result<CacheStorage, JsError> {
        match self.absent {}
    }
}

impl WorkerNavigator {
    /// `WorkerNavigator.serviceWorker`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WorkerNavigator.serviceWorker`).
    #[cfg_attr(rydshift, rydshift::host(getter = "serviceWorker"))]
    pub fn service_worker(
        &self,
        feature: crate::features::WorkerNavigatorServiceWorker,
    ) -> ServiceWorkerContainer {
        let _ = feature;
        match self.absent {}
    }
}

impl Global {
    /// `Global.caches`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "caches", throws))]
    pub fn caches(&self) -> Result<CacheStorage, JsError> {
        match self.absent {}
    }
}

/// The dictionary `CacheQueryOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct CacheQueryOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "ignoreSearch"))]
    pub ignore_search: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "ignoreMethod"))]
    pub ignore_method: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "ignoreVary"))]
    pub ignore_vary: Option<bool>,
}

/// The enumeration `ServiceWorkerState`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ServiceWorkerState {
    #[cfg_attr(rydshift, rydshift::host(value = "parsed"))]
    Parsed,
    #[cfg_attr(rydshift, rydshift::host(value = "installing"))]
    Installing,
    #[cfg_attr(rydshift, rydshift::host(value = "installed"))]
    Installed,
    #[cfg_attr(rydshift, rydshift::host(value = "activating"))]
    Activating,
    #[cfg_attr(rydshift, rydshift::host(value = "activated"))]
    Activated,
    #[cfg_attr(rydshift, rydshift::host(value = "redundant"))]
    Redundant,
}

/// The enumeration `ServiceWorkerUpdateViaCache`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ServiceWorkerUpdateViaCache {
    #[cfg_attr(rydshift, rydshift::host(value = "imports"))]
    Imports,
    #[cfg_attr(rydshift, rydshift::host(value = "all"))]
    All,
    #[cfg_attr(rydshift, rydshift::host(value = "none"))]
    None,
}

/// The dictionary `RegistrationOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RegistrationOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "scope"))]
    pub scope: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: Option<WorkerType>,
    #[cfg_attr(rydshift, rydshift::host(member = "updateViaCache"))]
    pub update_via_cache: Option<ServiceWorkerUpdateViaCache>,
}

/// The dictionary `NavigationPreloadState`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct NavigationPreloadState {
    #[cfg_attr(rydshift, rydshift::host(member = "enabled"))]
    pub enabled: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "headerValue"))]
    pub header_value: Option<String>,
}

/// The enumeration `FrameType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FrameType {
    #[cfg_attr(rydshift, rydshift::host(value = "auxiliary"))]
    Auxiliary,
    #[cfg_attr(rydshift, rydshift::host(value = "top-level"))]
    TopLevel,
    #[cfg_attr(rydshift, rydshift::host(value = "nested"))]
    Nested,
    #[cfg_attr(rydshift, rydshift::host(value = "none"))]
    None,
}

/// The enumeration `ClientType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ClientType {
    #[cfg_attr(rydshift, rydshift::host(value = "window"))]
    Window,
    #[cfg_attr(rydshift, rydshift::host(value = "worker"))]
    Worker,
    #[cfg_attr(rydshift, rydshift::host(value = "sharedworker"))]
    Sharedworker,
    #[cfg_attr(rydshift, rydshift::host(value = "all"))]
    All,
}
