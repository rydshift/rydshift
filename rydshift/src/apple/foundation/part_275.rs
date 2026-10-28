// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UrlRequest {
    /// Sets `Foundation.URLRequest.assumesHTTP3Capable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "assumesHTTP3Capable", set))]
    pub fn set_assumes_http3_capable(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLRequest.attribution`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attribution"))]
    pub fn attribution(&self) -> NsurlRequestAttribution {
        match self.absent {}
    }

    /// Sets `Foundation.URLRequest.attribution`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attribution", set))]
    pub fn set_attribution(&mut self, value: NsurlRequestAttribution) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLRequest.requiresDNSSECValidation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requiresDNSSECValidation"))]
    pub fn requires_dnssec_validation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.URLRequest.requiresDNSSECValidation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "requiresDNSSECValidation", set)
    )]
    pub fn set_requires_dnssec_validation(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLRequest.allowsPersistentDNS`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsPersistentDNS"))]
    pub fn allows_persistent_dns(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.URLRequest.allowsPersistentDNS`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsPersistentDNS", set))]
    pub fn set_allows_persistent_dns(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLRequest.httpMethod`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpMethod"))]
    pub fn http_method(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.URLRequest.httpMethod`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpMethod", set))]
    pub fn set_http_method(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLRequest.value(forHTTPHeaderField:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "value(forHTTPHeaderField:)"))]
    pub fn value(&self, field: &str) -> Option<String> {
        let _ = field;
        match self.absent {}
    }
}
