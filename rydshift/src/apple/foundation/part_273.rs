// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlProtectionSpace {
    /// `Foundation.URLProtectionSpace.init(host:port:protocol:realm:authenticationMethod:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(host:port:protocol:realm:authenticationMethod:)")
    )]
    pub fn with_host_port_protocol_realm_authentication_method(
        platform: Platform,
        host: &str,
        port: isize,
        protocol: Option<&str>,
        realm: Option<&str>,
        authentication_method: Option<&str>,
    ) -> UrlProtectionSpace {
        let _ = (host, port, protocol, realm, authentication_method);
        platform.never()
    }

    /// `Foundation.URLProtectionSpace.init(proxyHost:port:type:realm:authenticationMethod:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(proxyHost:port:type:realm:authenticationMethod:)")
    )]
    pub fn with_proxy_host_port_type_realm_authentication_method(
        platform: Platform,
        host: &str,
        port: isize,
        type_: Option<&str>,
        realm: Option<&str>,
        authentication_method: Option<&str>,
    ) -> UrlProtectionSpace {
        let _ = (host, port, type_, realm, authentication_method);
        platform.never()
    }

    /// `Foundation.URLProtectionSpace.realm`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "realm"))]
    pub fn realm(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLProtectionSpace.receivesCredentialSecurely`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "receivesCredentialSecurely")
    )]
    pub fn receives_credential_securely(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.URLProtectionSpace.host`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "host"))]
    pub fn host(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URLProtectionSpace.port`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "port"))]
    pub fn port(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.URLProtectionSpace.proxyType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "proxyType"))]
    pub fn proxy_type(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLProtectionSpace.protocol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "protocol"))]
    pub fn protocol(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLProtectionSpace.authenticationMethod`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "authenticationMethod"))]
    pub fn authentication_method(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URLProtectionSpace.isProxy()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isProxy()"))]
    pub fn is_proxy(&self) -> bool {
        match self.absent {}
    }
}

impl UrlProtectionSpace {
    /// `Foundation.URLProtectionSpace.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UrlProtectionSpace> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.URLProtectionSpace.distinguishedNames`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "distinguishedNames"))]
    pub fn distinguished_names(&self) -> Option<Vec<Vec<u8>>> {
        match self.absent {}
    }

    /// `Foundation.URLProtectionSpace.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UrlProtectionSpace {
        platform.never()
    }
}

/// `Foundation.URLProtocol`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.URLProtocol"))]
pub struct UrlProtocol {
    absent: Absent,
}

impl Clone for UrlProtocol {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlProtocol {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.URLProtocol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlProtocol> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlProtocol) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UrlProtocol {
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

    /// `Foundation.URLProtocol.task`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "task"))]
    pub fn task(&self) -> Option<UrlSessionTask> {
        match self.absent {}
    }
}
