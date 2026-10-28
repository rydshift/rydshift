// What `service-workers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Cache`: [MDN](https://developer.mozilla.org/docs/Web/API/Cache).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Cache"))]
pub struct Cache {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Cache {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Cache {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Cache {}

impl Handle for Cache {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Cache {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Cache"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Cache {
    /// `Cache.match`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "match", throws, promise))]
    pub fn match_(&self, request: RequestInfo) -> Promised<Result<Option<Response>, JsError>> {
        let _ = request;
        match self.absent {}
    }

    /// `Cache.match`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "match", throws, promise))]
    pub fn match_with_options(
        &self,
        request: RequestInfo,
        options: &CacheQueryOptions,
    ) -> Promised<Result<Option<Response>, JsError>> {
        let _ = (request, options);
        match self.absent {}
    }

    /// `Cache.matchAll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "matchAll", throws, promise))]
    pub fn match_all(&self) -> Promised<Result<Vec<Response>, JsError>> {
        match self.absent {}
    }

    /// `Cache.matchAll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "matchAll", throws, promise))]
    pub fn match_all_with_request(
        &self,
        request: RequestInfo,
    ) -> Promised<Result<Vec<Response>, JsError>> {
        let _ = request;
        match self.absent {}
    }

    /// `Cache.matchAll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "matchAll", throws, promise))]
    pub fn match_all_with_request_and_options(
        &self,
        request: RequestInfo,
        options: &CacheQueryOptions,
    ) -> Promised<Result<Vec<Response>, JsError>> {
        let _ = (request, options);
        match self.absent {}
    }

    /// `Cache.add`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "add", throws, promise))]
    pub fn add(&self, request: RequestInfo) -> Promised<Result<(), JsError>> {
        let _ = request;
        match self.absent {}
    }

    /// `Cache.addAll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addAll", throws, promise))]
    pub fn add_all(&self, requests: &[RequestInfo]) -> Promised<Result<(), JsError>> {
        let _ = requests;
        match self.absent {}
    }

    /// `Cache.put`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "put", throws, promise))]
    pub fn put(&self, request: RequestInfo, response: &Response) -> Promised<Result<(), JsError>> {
        let _ = (request, response);
        match self.absent {}
    }

    /// `Cache.delete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "delete", throws, promise))]
    pub fn delete(&self, request: RequestInfo) -> Promised<Result<bool, JsError>> {
        let _ = request;
        match self.absent {}
    }

    /// `Cache.delete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "delete", throws, promise))]
    pub fn delete_with_options(
        &self,
        request: RequestInfo,
        options: &CacheQueryOptions,
    ) -> Promised<Result<bool, JsError>> {
        let _ = (request, options);
        match self.absent {}
    }
}

impl Cache {
    /// `Cache.keys`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "keys", throws, promise))]
    pub fn keys(&self) -> Promised<Result<Vec<Request>, JsError>> {
        match self.absent {}
    }

    /// `Cache.keys`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "keys", throws, promise))]
    pub fn keys_with_request(
        &self,
        request: RequestInfo,
    ) -> Promised<Result<Vec<Request>, JsError>> {
        let _ = request;
        match self.absent {}
    }

    /// `Cache.keys`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "keys", throws, promise))]
    pub fn keys_with_request_and_options(
        &self,
        request: RequestInfo,
        options: &CacheQueryOptions,
    ) -> Promised<Result<Vec<Request>, JsError>> {
        let _ = (request, options);
        match self.absent {}
    }
}

/// `CacheStorage`: [MDN](https://developer.mozilla.org/docs/Web/API/CacheStorage).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CacheStorage"))]
pub struct CacheStorage {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for CacheStorage {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CacheStorage {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CacheStorage {}

impl Handle for CacheStorage {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CacheStorage {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CacheStorage"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
