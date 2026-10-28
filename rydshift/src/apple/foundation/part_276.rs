// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `Foundation.URLResource`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.URLResource"))]
pub struct UrlResource {
    absent: Absent,
}

impl Clone for UrlResource {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlResource {
    /// `Foundation.URLResource.bundle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bundle"))]
    pub fn bundle(&self) -> Bundle {
        match self.absent {}
    }

    /// `Foundation.URLResource.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URLResource.subdirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subdirectory"))]
    pub fn subdirectory(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLResource.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Locale {
        match self.absent {}
    }

    /// Sets `Foundation.URLResource.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&mut self, value: &Locale) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLResource.init(name:subdirectory:locale:bundle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(name:subdirectory:locale:bundle:)")
    )]
    pub fn with_name_subdirectory_locale_bundle(
        platform: Platform,
        name: &str,
        subdirectory: Option<&str>,
        locale: &Locale,
        bundle: &Bundle,
    ) -> UrlResource {
        let _ = (name, subdirectory, locale, bundle);
        platform.never()
    }

    /// `Foundation.URLResource.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.URLResourceValues`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.URLResourceValues")
)]
pub struct UrlResourceValues {
    absent: Absent,
}

impl Clone for UrlResourceValues {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
