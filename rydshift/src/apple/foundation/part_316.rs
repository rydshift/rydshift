// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlProtocol {
    /// `Foundation.URLProtocol.init(request:cachedResponse:client:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(request:cachedResponse:client:)")
    )]
    pub fn with_request_cached_response_client(
        platform: Platform,
        request: &UrlRequest,
        cached_response: Option<&CachedUrlResponse>,
        client: Option<&AnyUrlProtocolClient>,
    ) -> UrlProtocol {
        let _ = (request, cached_response, client);
        platform.never()
    }

    /// `Foundation.URLProtocol.client`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "client"))]
    pub fn client(&self) -> Option<AnyUrlProtocolClient> {
        match self.absent {}
    }

    /// `Foundation.URLProtocol.request`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "request"))]
    pub fn request(&self) -> UrlRequest {
        match self.absent {}
    }

    /// `Foundation.URLProtocol.cachedResponse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cachedResponse"))]
    pub fn cached_response(&self) -> Option<CachedUrlResponse> {
        match self.absent {}
    }

    /// `Foundation.URLProtocol.canInit(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "canInit(with:)"))]
    pub fn can_init_with_url_request(platform: Platform, request: &UrlRequest) -> bool {
        let _ = request;
        platform.never()
    }

    /// `Foundation.URLProtocol.canonicalRequest(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "canonicalRequest(for:)")
    )]
    pub fn canonical_request(platform: Platform, request: &UrlRequest) -> UrlRequest {
        let _ = request;
        platform.never()
    }

    /// `Foundation.URLProtocol.requestIsCacheEquivalent(_:to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "requestIsCacheEquivalent(_:to:)")
    )]
    pub fn request_is_cache_equivalent(platform: Platform, a: &UrlRequest, b: &UrlRequest) -> bool {
        let _ = (a, b);
        platform.never()
    }

    /// `Foundation.URLProtocol.startLoading()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "startLoading()"))]
    pub fn start_loading(&self) {
        match self.absent {}
    }

    /// `Foundation.URLProtocol.stopLoading()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stopLoading()"))]
    pub fn stop_loading(&self) {
        match self.absent {}
    }

    /// `Foundation.URLProtocol.setProperty(_:forKey:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "setProperty(_:forKey:in:)")
    )]
    pub fn set_property(
        platform: Platform,
        value: &NsObject,
        key: &str,
        request: &NsMutableUrlRequest,
    ) {
        let _ = (value, key, request);
        platform.never()
    }
}

impl UrlProtocol {
    /// `Foundation.URLProtocol.removeProperty(forKey:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "removeProperty(forKey:in:)")
    )]
    pub fn remove_property(platform: Platform, key: &str, request: &NsMutableUrlRequest) {
        let _ = (key, request);
        platform.never()
    }

    /// `Foundation.URLProtocol.canInit(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "canInit(with:)"))]
    pub fn can_init_with_url_session_task(platform: Platform, task: &UrlSessionTask) -> bool {
        let _ = task;
        platform.never()
    }

    /// `Foundation.URLProtocol.init(task:cachedResponse:client:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(task:cachedResponse:client:)")
    )]
    pub fn with_task_cached_response_client(
        platform: Platform,
        task: &UrlSessionTask,
        cached_response: Option<&CachedUrlResponse>,
        client: Option<&AnyUrlProtocolClient>,
    ) -> UrlProtocol {
        let _ = (task, cached_response, client);
        platform.never()
    }

    /// `Foundation.URLProtocol.task`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "task"))]
    pub fn task(&self) -> Option<UrlSessionTask> {
        match self.absent {}
    }

    /// `Foundation.URLProtocol.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UrlProtocol {
        platform.never()
    }
}

/// `any Foundation.URLProtocolClient`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.URLProtocolClient")
)]
pub struct AnyUrlProtocolClient {
    pub(crate) absent: Absent,
}

impl Clone for AnyUrlProtocolClient {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUrlProtocolClient {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUrlProtocolClient) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `Foundation.URLQueryItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.URLQueryItem"))]
pub struct UrlQueryItem {
    pub(crate) absent: Absent,
}

impl Clone for UrlQueryItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlQueryItem {
    /// `Foundation.URLQueryItem.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.URLQueryItem.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&mut self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLQueryItem.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value"))]
    pub fn value(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.URLQueryItem.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value", set))]
    pub fn set_value(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLQueryItem.init(name:value:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:value:)"))]
    pub fn with_name_value(platform: Platform, name: &str, value: Option<&str>) -> UrlQueryItem {
        let _ = (name, value);
        platform.never()
    }

    /// `Foundation.URLQueryItem.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.URLQueryItem.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URLQueryItem.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}
