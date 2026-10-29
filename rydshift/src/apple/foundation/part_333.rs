// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UrlSessionConfiguration {
    /// `Foundation.URLSessionConfiguration.urlCache`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "urlCache"))]
    pub fn url_cache(&self) -> Option<UrlCache> {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.urlCache`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "urlCache", set))]
    pub fn set_url_cache(&self, value: Option<&UrlCache>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionConfiguration.usesClassicLoadingMode`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "usesClassicLoadingMode",
            available = "macOS 15.4, iOS 18.4, macCatalyst 18.4"
        )
    )]
    pub fn uses_classic_loading_mode(&self, since: SinceMacos15_4Ios18_4Catalyst18_4) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.usesClassicLoadingMode`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "usesClassicLoadingMode",
            set,
            available = "macOS 15.4, iOS 18.4, macCatalyst 18.4"
        )
    )]
    pub fn set_uses_classic_loading_mode(
        &self,
        since: SinceMacos15_4Ios18_4Catalyst18_4,
        value: bool,
    ) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `Foundation.URLSessionConfiguration.enablesEarlyData`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "enablesEarlyData",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn enables_early_data(&self, since: Since26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.enablesEarlyData`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "enablesEarlyData",
            set,
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_enables_early_data(&self, since: Since26_0, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }
}

/// `any Foundation.URLSessionDataDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.URLSessionDataDelegate")
)]
pub struct AnyUrlSessionDataDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyUrlSessionDataDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUrlSessionDataDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUrlSessionDataDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUrlSessionDataDelegate {
    /// An object that conforms to `Foundation.URLSessionDataDelegate` by `value`'s impl of `UrlSessionDataDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UrlSessionDataDelegate>(main: MainThread, value: T) -> AnyUrlSessionDataDelegate {
        let _ = value;
        main.never()
    }
}

/// `Foundation.URLSessionDataDelegate`, which a type conforms to through an adapter: `AnyUrlSessionDataDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "Foundation.URLSessionDataDelegate")
)]
pub trait UrlSessionDataDelegate: Sized + 'static {}
