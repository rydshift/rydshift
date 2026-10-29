// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsurlRequest {
    /// `Foundation.NSURLRequest.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }

    /// `Foundation.NSURLRequest.init(url:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(url:)"))]
    pub fn with_url(platform: Platform, url: &Url) -> NsurlRequest {
        let _ = url;
        platform.never()
    }

    /// `Foundation.NSURLRequest.init(url:cachePolicy:timeoutInterval:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(url:cachePolicy:timeoutInterval:)")
    )]
    pub fn with_url_cache_policy_timeout_interval(
        platform: Platform,
        url: &Url,
        cache_policy: NsurlRequestCachePolicy,
        timeout_interval: f64,
    ) -> NsurlRequest {
        let _ = (url, cache_policy, timeout_interval);
        platform.never()
    }

    /// `Foundation.NSURLRequest.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.cachePolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cachePolicy"))]
    pub fn cache_policy(&self) -> NsurlRequestCachePolicy {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.timeoutInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeoutInterval"))]
    pub fn timeout_interval(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.mainDocumentURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mainDocumentURL"))]
    pub fn main_document_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.networkServiceType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "networkServiceType"))]
    pub fn network_service_type(&self) -> NsurlRequestNetworkServiceType {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.allowsCellularAccess`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsCellularAccess"))]
    pub fn allows_cellular_access(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.allowsExpensiveNetworkAccess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsExpensiveNetworkAccess")
    )]
    pub fn allows_expensive_network_access(&self) -> bool {
        match self.absent {}
    }
}

impl NsurlRequest {
    /// `Foundation.NSURLRequest.allowsConstrainedNetworkAccess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsConstrainedNetworkAccess")
    )]
    pub fn allows_constrained_network_access(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.allowsUltraConstrainedNetworkAccess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "allowsUltraConstrainedNetworkAccess",
            available = "macOS 26.1, iOS 26.1, macCatalyst 26.1"
        )
    )]
    pub fn allows_ultra_constrained_network_access(&self, since: Since26_1) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.assumesHTTP3Capable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "assumesHTTP3Capable"))]
    pub fn assumes_http3_capable(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.attribution`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attribution"))]
    pub fn attribution(&self) -> NsurlRequestAttribution {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.requiresDNSSECValidation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requiresDNSSECValidation"))]
    pub fn requires_dnssec_validation(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.allowsPersistentDNS`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsPersistentDNS"))]
    pub fn allows_persistent_dns(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.cookiePartitionIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "cookiePartitionIdentifier",
            available = "macOS 15.2, iOS 18.2, macCatalyst 18.2"
        )
    )]
    pub fn cookie_partition_identifier(
        &self,
        since: SinceMacos15_2Ios18_2Catalyst18_2,
    ) -> Option<String> {
        let _ = since;
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsurlRequest> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSURLRequest.httpMethod`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpMethod"))]
    pub fn http_method(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.value(forHTTPHeaderField:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "value(forHTTPHeaderField:)"))]
    pub fn value(&self, field: &str) -> Option<String> {
        let _ = field;
        match self.absent {}
    }
}

impl NsurlRequest {
    /// `Foundation.NSURLRequest.httpBody`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpBody"))]
    pub fn http_body(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.httpBodyStream`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpBodyStream"))]
    pub fn http_body_stream(&self) -> Option<InputStream> {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.httpShouldHandleCookies`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpShouldHandleCookies"))]
    pub fn http_should_handle_cookies(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsurlRequest {
        platform.never()
    }

    /// `Foundation.NSURLRequest.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `Foundation.NSURLRequest.Attribution`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSURLRequest.Attribution")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsurlRequestAttribution(pub usize);

impl NsurlRequestAttribution {
    /// `Foundation.NSURLRequest.Attribution.developer`.
    pub const DEVELOPER: NsurlRequestAttribution = NsurlRequestAttribution(0);

    /// `Foundation.NSURLRequest.Attribution.user`.
    pub const USER: NsurlRequestAttribution = NsurlRequestAttribution(1);
}

/// `Foundation.NSURLRequest.CachePolicy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSURLRequest.CachePolicy")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsurlRequestCachePolicy(pub usize);
