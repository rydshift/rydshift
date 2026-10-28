// What `service-workers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CacheStorage {
    /// `CacheStorage.match`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "match", throws, promise))]
    pub fn match_(&self, request: RequestInfo) -> Promised<Result<Option<Response>, JsError>> {
        let _ = request;
        match self.absent {}
    }

    /// `CacheStorage.match`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "match", throws, promise))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(method = "has", promise))]
    pub fn has(&self, cache_name: &str) -> Promised<bool> {
        let _ = cache_name;
        match self.absent {}
    }

    /// `CacheStorage.open`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "open", throws, promise))]
    pub fn open(&self, cache_name: &str) -> Promised<Result<Cache, QuotaExceededErrorException>> {
        let _ = cache_name;
        match self.absent {}
    }

    /// `CacheStorage.delete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "delete", throws, promise))]
    pub fn delete(&self, cache_name: &str) -> Promised<Result<bool, JsError>> {
        let _ = cache_name;
        match self.absent {}
    }

    /// `CacheStorage.keys`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "keys", promise))]
    pub fn keys(&self) -> Promised<Vec<String>> {
        match self.absent {}
    }
}

impl Global {
    /// `Global.caches`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "caches", throws))]
    pub fn caches(&self) -> Result<CacheStorage, JsError> {
        match self.absent {}
    }
}

/// The dictionary `CacheQueryOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct CacheQueryOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "ignoreSearch"))]
    pub ignore_search: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "ignoreMethod"))]
    pub ignore_method: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "ignoreVary"))]
    pub ignore_vary: Option<bool>,
}

/// The enumeration `ServiceWorkerState`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ServiceWorkerState {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "parsed"))]
    Parsed,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "installing"))]
    Installing,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "installed"))]
    Installed,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "activating"))]
    Activating,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "activated"))]
    Activated,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "redundant"))]
    Redundant,
}

/// The enumeration `ServiceWorkerUpdateViaCache`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ServiceWorkerUpdateViaCache {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "imports"))]
    Imports,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "all"))]
    All,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "none"))]
    None,
}

/// The dictionary `RegistrationOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct RegistrationOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "scope"))]
    pub scope: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: Option<WorkerType>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "updateViaCache"))]
    pub update_via_cache: Option<ServiceWorkerUpdateViaCache>,
}

/// The dictionary `NavigationPreloadState`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct NavigationPreloadState {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "enabled"))]
    pub enabled: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "headerValue"))]
    pub header_value: Option<String>,
}

/// The enumeration `FrameType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FrameType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "auxiliary"))]
    Auxiliary,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "top-level"))]
    TopLevel,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "nested"))]
    Nested,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "none"))]
    None,
}

/// The enumeration `ClientType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ClientType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "window"))]
    Window,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "worker"))]
    Worker,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "sharedworker"))]
    Sharedworker,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "all"))]
    All,
}

/// The dictionary `ClientQueryOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ClientQueryOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "includeUncontrolled"))]
    pub include_uncontrolled: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: Option<ClientType>,
}

/// The dictionary `ExtendableEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ExtendableEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
}

/// The dictionary `RouterRule`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct RouterRule {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "condition"))]
    pub condition: RouterCondition,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "source"))]
    pub source: RouterSource,
}
