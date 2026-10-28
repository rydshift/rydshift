// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMutableUrlRequest {
    /// `Foundation.NSMutableURLRequest.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `Foundation.NSMutableURLRequest.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url", set))]
    pub fn set_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMutableURLRequest.cachePolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cachePolicy"))]
    pub fn cache_policy(&self) -> NsurlRequestCachePolicy {
        match self.absent {}
    }

    /// Sets `Foundation.NSMutableURLRequest.cachePolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cachePolicy", set))]
    pub fn set_cache_policy(&self, value: NsurlRequestCachePolicy) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMutableURLRequest.timeoutInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeoutInterval"))]
    pub fn timeout_interval(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `Foundation.NSMutableURLRequest.timeoutInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeoutInterval", set))]
    pub fn set_timeout_interval(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMutableURLRequest.mainDocumentURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mainDocumentURL"))]
    pub fn main_document_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `Foundation.NSMutableURLRequest.mainDocumentURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mainDocumentURL", set))]
    pub fn set_main_document_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMutableURLRequest.networkServiceType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "networkServiceType"))]
    pub fn network_service_type(&self) -> NsurlRequestNetworkServiceType {
        match self.absent {}
    }

    /// Sets `Foundation.NSMutableURLRequest.networkServiceType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "networkServiceType", set))]
    pub fn set_network_service_type(&self, value: NsurlRequestNetworkServiceType) {
        let _ = value;
        match self.absent {}
    }
}

impl NsMutableUrlRequest {
    /// `Foundation.NSMutableURLRequest.allowsCellularAccess`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsCellularAccess"))]
    pub fn allows_cellular_access(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSMutableURLRequest.allowsCellularAccess`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsCellularAccess", set))]
    pub fn set_allows_cellular_access(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMutableURLRequest.allowsExpensiveNetworkAccess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsExpensiveNetworkAccess")
    )]
    pub fn allows_expensive_network_access(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSMutableURLRequest.allowsExpensiveNetworkAccess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsExpensiveNetworkAccess", set)
    )]
    pub fn set_allows_expensive_network_access(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMutableURLRequest.allowsConstrainedNetworkAccess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsConstrainedNetworkAccess")
    )]
    pub fn allows_constrained_network_access(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSMutableURLRequest.allowsConstrainedNetworkAccess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsConstrainedNetworkAccess", set)
    )]
    pub fn set_allows_constrained_network_access(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMutableURLRequest.allowsUltraConstrainedNetworkAccess`.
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

    /// Sets `Foundation.NSMutableURLRequest.allowsUltraConstrainedNetworkAccess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "allowsUltraConstrainedNetworkAccess",
            set,
            available = "macOS 26.1, iOS 26.1, macCatalyst 26.1"
        )
    )]
    pub fn set_allows_ultra_constrained_network_access(&self, since: Since26_1, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `Foundation.NSMutableURLRequest.assumesHTTP3Capable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "assumesHTTP3Capable"))]
    pub fn assumes_http3_capable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSMutableURLRequest.assumesHTTP3Capable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "assumesHTTP3Capable", set))]
    pub fn set_assumes_http3_capable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
