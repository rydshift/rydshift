// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlSessionConfiguration {
    /// `Foundation.URLSessionConfiguration.networkServiceType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "networkServiceType"))]
    pub fn network_service_type(&self) -> NsurlRequestNetworkServiceType {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.networkServiceType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "networkServiceType", set))]
    pub fn set_network_service_type(&self, value: NsurlRequestNetworkServiceType) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionConfiguration.allowsCellularAccess`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsCellularAccess"))]
    pub fn allows_cellular_access(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.allowsCellularAccess`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsCellularAccess", set))]
    pub fn set_allows_cellular_access(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionConfiguration.allowsExpensiveNetworkAccess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsExpensiveNetworkAccess")
    )]
    pub fn allows_expensive_network_access(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.allowsExpensiveNetworkAccess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsExpensiveNetworkAccess", set)
    )]
    pub fn set_allows_expensive_network_access(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionConfiguration.allowsConstrainedNetworkAccess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsConstrainedNetworkAccess")
    )]
    pub fn allows_constrained_network_access(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.allowsConstrainedNetworkAccess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsConstrainedNetworkAccess", set)
    )]
    pub fn set_allows_constrained_network_access(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionConfiguration.allowsUltraConstrainedNetworkAccess`.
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

    /// Sets `Foundation.URLSessionConfiguration.allowsUltraConstrainedNetworkAccess`.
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
}

impl UrlSessionConfiguration {
    /// `Foundation.URLSessionConfiguration.requiresDNSSECValidation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requiresDNSSECValidation"))]
    pub fn requires_dnssec_validation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.requiresDNSSECValidation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "requiresDNSSECValidation", set)
    )]
    pub fn set_requires_dnssec_validation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionConfiguration.waitsForConnectivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "waitsForConnectivity"))]
    pub fn waits_for_connectivity(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.waitsForConnectivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "waitsForConnectivity", set))]
    pub fn set_waits_for_connectivity(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionConfiguration.isDiscretionary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDiscretionary"))]
    pub fn is_discretionary(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.isDiscretionary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDiscretionary", set))]
    pub fn set_is_discretionary(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionConfiguration.sharedContainerIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sharedContainerIdentifier"))]
    pub fn shared_container_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.sharedContainerIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sharedContainerIdentifier", set)
    )]
    pub fn set_shared_container_identifier(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionConfiguration.sessionSendsLaunchEvents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sessionSendsLaunchEvents"))]
    pub fn session_sends_launch_events(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.sessionSendsLaunchEvents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sessionSendsLaunchEvents", set)
    )]
    pub fn set_session_sends_launch_events(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UrlSessionConfiguration {
    /// `Foundation.URLSessionConfiguration.httpShouldSetCookies`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpShouldSetCookies"))]
    pub fn http_should_set_cookies(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.httpShouldSetCookies`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpShouldSetCookies", set))]
    pub fn set_http_should_set_cookies(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionConfiguration.httpCookieAcceptPolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpCookieAcceptPolicy"))]
    pub fn http_cookie_accept_policy(&self) -> HttpCookieAcceptPolicy {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.httpCookieAcceptPolicy`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "httpCookieAcceptPolicy", set)
    )]
    pub fn set_http_cookie_accept_policy(&self, value: HttpCookieAcceptPolicy) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionConfiguration.httpMaximumConnectionsPerHost`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "httpMaximumConnectionsPerHost")
    )]
    pub fn http_maximum_connections_per_host(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.httpMaximumConnectionsPerHost`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "httpMaximumConnectionsPerHost", set)
    )]
    pub fn set_http_maximum_connections_per_host(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionConfiguration.httpCookieStorage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpCookieStorage"))]
    pub fn http_cookie_storage(&self) -> Option<HttpCookieStorage> {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.httpCookieStorage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpCookieStorage", set))]
    pub fn set_http_cookie_storage(&self, value: Option<&HttpCookieStorage>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionConfiguration.urlCredentialStorage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "urlCredentialStorage"))]
    pub fn url_credential_storage(&self) -> Option<UrlCredentialStorage> {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.urlCredentialStorage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "urlCredentialStorage", set))]
    pub fn set_url_credential_storage(&self, value: Option<&UrlCredentialStorage>) {
        let _ = value;
        match self.absent {}
    }
}
