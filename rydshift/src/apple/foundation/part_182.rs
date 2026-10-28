// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMutableUrlRequest {
    /// `Foundation.NSMutableURLRequest.attribution`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attribution"))]
    pub fn attribution(&self) -> NsurlRequestAttribution {
        match self.absent {}
    }

    /// Sets `Foundation.NSMutableURLRequest.attribution`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attribution", set))]
    pub fn set_attribution(&self, value: NsurlRequestAttribution) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMutableURLRequest.requiresDNSSECValidation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requiresDNSSECValidation"))]
    pub fn requires_dnssec_validation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSMutableURLRequest.requiresDNSSECValidation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "requiresDNSSECValidation", set)
    )]
    pub fn set_requires_dnssec_validation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMutableURLRequest.allowsPersistentDNS`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsPersistentDNS"))]
    pub fn allows_persistent_dns(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSMutableURLRequest.allowsPersistentDNS`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsPersistentDNS", set))]
    pub fn set_allows_persistent_dns(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMutableURLRequest.cookiePartitionIdentifier`.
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

    /// Sets `Foundation.NSMutableURLRequest.cookiePartitionIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "cookiePartitionIdentifier",
            set,
            available = "macOS 15.2, iOS 18.2, macCatalyst 18.2"
        )
    )]
    pub fn set_cookie_partition_identifier(
        &self,
        since: SinceMacos15_2Ios18_2Catalyst18_2,
        value: Option<&str>,
    ) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `Foundation.NSMutableURLRequest.httpMethod`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpMethod"))]
    pub fn http_method(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.NSMutableURLRequest.httpMethod`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpMethod", set))]
    pub fn set_http_method(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

impl NsMutableUrlRequest {
    /// `Foundation.NSMutableURLRequest.setValue(_:forHTTPHeaderField:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setValue(_:forHTTPHeaderField:)")
    )]
    pub fn set_value(&self, value: Option<&str>, field: &str) {
        let _ = (value, field);
        match self.absent {}
    }

    /// `Foundation.NSMutableURLRequest.addValue(_:forHTTPHeaderField:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addValue(_:forHTTPHeaderField:)")
    )]
    pub fn add_value(&self, value: &str, field: &str) {
        let _ = (value, field);
        match self.absent {}
    }

    /// `Foundation.NSMutableURLRequest.httpBody`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpBody"))]
    pub fn http_body(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// Sets `Foundation.NSMutableURLRequest.httpBody`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpBody", set))]
    pub fn set_http_body(&self, value: Option<&[u8]>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMutableURLRequest.httpBodyStream`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpBodyStream"))]
    pub fn http_body_stream(&self) -> Option<InputStream> {
        match self.absent {}
    }

    /// Sets `Foundation.NSMutableURLRequest.httpBodyStream`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpBodyStream", set))]
    pub fn set_http_body_stream(&self, value: Option<&InputStream>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMutableURLRequest.httpShouldHandleCookies`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpShouldHandleCookies"))]
    pub fn http_should_handle_cookies(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSMutableURLRequest.httpShouldHandleCookies`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "httpShouldHandleCookies", set)
    )]
    pub fn set_http_should_handle_cookies(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMutableURLRequest.init(url:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(url:)"))]
    pub fn with_url(platform: Platform, url: &Url) -> NsMutableUrlRequest {
        let _ = url;
        platform.never()
    }

    /// `Foundation.NSMutableURLRequest.init(url:cachePolicy:timeoutInterval:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(url:cachePolicy:timeoutInterval:)")
    )]
    pub fn with_url_cache_policy_timeout_interval(
        platform: Platform,
        url: &Url,
        cache_policy: NsurlRequestCachePolicy,
        timeout_interval: f64,
    ) -> NsMutableUrlRequest {
        let _ = (url, cache_policy, timeout_interval);
        platform.never()
    }
}

impl NsMutableUrlRequest {
    /// `Foundation.NSMutableURLRequest.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsMutableUrlRequest> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSMutableURLRequest.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMutableUrlRequest {
        platform.never()
    }
}
