// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.URLRequest`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.URLRequest"))]
pub struct UrlRequest {
    pub(crate) absent: Absent,
}

impl Clone for UrlRequest {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlRequest {
    /// `Foundation.URLRequest.init(url:cachePolicy:timeoutInterval:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(url:cachePolicy:timeoutInterval:)")
    )]
    pub fn with_url_cache_policy_timeout_interval(
        platform: Platform,
        url: &Url,
        cache_policy: NsurlRequestCachePolicy,
        timeout_interval: f64,
    ) -> UrlRequest {
        let _ = (url, cache_policy, timeout_interval);
        platform.never()
    }

    /// `Foundation.URLRequest.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `Foundation.URLRequest.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url", set))]
    pub fn set_url(&mut self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLRequest.cachePolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cachePolicy"))]
    pub fn cache_policy(&self) -> NsurlRequestCachePolicy {
        match self.absent {}
    }

    /// Sets `Foundation.URLRequest.cachePolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cachePolicy", set))]
    pub fn set_cache_policy(&mut self, value: NsurlRequestCachePolicy) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLRequest.timeoutInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeoutInterval"))]
    pub fn timeout_interval(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `Foundation.URLRequest.timeoutInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeoutInterval", set))]
    pub fn set_timeout_interval(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLRequest.mainDocumentURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mainDocumentURL"))]
    pub fn main_document_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `Foundation.URLRequest.mainDocumentURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mainDocumentURL", set))]
    pub fn set_main_document_url(&mut self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLRequest.networkServiceType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "networkServiceType"))]
    pub fn network_service_type(&self) -> NsurlRequestNetworkServiceType {
        match self.absent {}
    }
}

impl UrlRequest {
    /// Sets `Foundation.URLRequest.networkServiceType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "networkServiceType", set))]
    pub fn set_network_service_type(&mut self, value: NsurlRequestNetworkServiceType) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLRequest.allowsCellularAccess`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsCellularAccess"))]
    pub fn allows_cellular_access(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.URLRequest.allowsCellularAccess`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsCellularAccess", set))]
    pub fn set_allows_cellular_access(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLRequest.allowsExpensiveNetworkAccess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsExpensiveNetworkAccess")
    )]
    pub fn allows_expensive_network_access(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.URLRequest.allowsExpensiveNetworkAccess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsExpensiveNetworkAccess", set)
    )]
    pub fn set_allows_expensive_network_access(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLRequest.allowsConstrainedNetworkAccess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsConstrainedNetworkAccess")
    )]
    pub fn allows_constrained_network_access(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.URLRequest.allowsConstrainedNetworkAccess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsConstrainedNetworkAccess", set)
    )]
    pub fn set_allows_constrained_network_access(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLRequest.allowsUltraConstrainedNetworkAccess`.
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

    /// Sets `Foundation.URLRequest.allowsUltraConstrainedNetworkAccess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "allowsUltraConstrainedNetworkAccess",
            set,
            available = "macOS 26.1, iOS 26.1, macCatalyst 26.1"
        )
    )]
    pub fn set_allows_ultra_constrained_network_access(&mut self, since: Since26_1, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `Foundation.URLRequest.assumesHTTP3Capable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "assumesHTTP3Capable"))]
    pub fn assumes_http3_capable(&self) -> bool {
        match self.absent {}
    }
}
