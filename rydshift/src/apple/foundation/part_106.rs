// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UrlRequest {
    /// `Foundation.URLRequest.setValue(_:forHTTPHeaderField:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setValue(_:forHTTPHeaderField:)")
    )]
    pub fn set_value(&mut self, value: Option<&str>, field: &str) {
        let _ = (value, field);
        match self.absent {}
    }

    /// `Foundation.URLRequest.addValue(_:forHTTPHeaderField:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addValue(_:forHTTPHeaderField:)")
    )]
    pub fn add_value(&mut self, value: &str, field: &str) {
        let _ = (value, field);
        match self.absent {}
    }

    /// `Foundation.URLRequest.httpBody`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpBody"))]
    pub fn http_body(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// Sets `Foundation.URLRequest.httpBody`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpBody", set))]
    pub fn set_http_body(&mut self, value: Option<&[u8]>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLRequest.httpBodyStream`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpBodyStream"))]
    pub fn http_body_stream(&self) -> Option<InputStream> {
        match self.absent {}
    }

    /// Sets `Foundation.URLRequest.httpBodyStream`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpBodyStream", set))]
    pub fn set_http_body_stream(&mut self, value: Option<&InputStream>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLRequest.httpShouldHandleCookies`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpShouldHandleCookies"))]
    pub fn http_should_handle_cookies(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.URLRequest.httpShouldHandleCookies`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "httpShouldHandleCookies", set)
    )]
    pub fn set_http_should_handle_cookies(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLRequest.cookiePartitionIdentifier`.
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

    /// Sets `Foundation.URLRequest.cookiePartitionIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "cookiePartitionIdentifier",
            set,
            available = "macOS 15.2, iOS 18.2, macCatalyst 18.2"
        )
    )]
    pub fn set_cookie_partition_identifier(
        &mut self,
        since: SinceMacos15_2Ios18_2Catalyst18_2,
        value: Option<&str>,
    ) {
        let _ = (since, value);
        match self.absent {}
    }
}

impl UrlRequest {
    /// `Foundation.URLRequest.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.URLRequest.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URLRequest.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `Foundation.URLResponse`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.URLResponse"))]
pub struct UrlResponse {
    pub(crate) absent: Absent,
}

impl Clone for UrlResponse {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlResponse {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.URLResponse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlResponse> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlResponse) -> bool {
        let _ = other;
        match self.absent {}
    }
}
