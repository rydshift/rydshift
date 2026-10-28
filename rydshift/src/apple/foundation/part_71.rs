// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl HttpCookie {
    /// `Foundation.HTTPCookie.version`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "version"))]
    pub fn version(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.HTTPCookie.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.HTTPCookie.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value"))]
    pub fn value(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.HTTPCookie.expiresDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "expiresDate"))]
    pub fn expires_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.HTTPCookie.isSessionOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSessionOnly"))]
    pub fn is_session_only(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.HTTPCookie.domain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "domain"))]
    pub fn domain(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.HTTPCookie.path`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "path"))]
    pub fn path(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.HTTPCookie.isSecure`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSecure"))]
    pub fn is_secure(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.HTTPCookie.isHTTPOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHTTPOnly"))]
    pub fn is_http_only(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.HTTPCookie.comment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "comment"))]
    pub fn comment(&self) -> Option<String> {
        match self.absent {}
    }
}

impl HttpCookie {
    /// `Foundation.HTTPCookie.commentURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "commentURL"))]
    pub fn comment_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.HTTPCookie.portList`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "portList"))]
    pub fn port_list(&self) -> Option<Vec<NsNumber>> {
        match self.absent {}
    }

    /// `Foundation.HTTPCookie.sameSitePolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sameSitePolicy"))]
    pub fn same_site_policy(&self) -> Option<HttpCookieStringPolicy> {
        match self.absent {}
    }

    /// `Foundation.HTTPCookie.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> HttpCookie {
        platform.never()
    }
}

/// `Foundation.HTTPCookie.AcceptPolicy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.HTTPCookie.AcceptPolicy")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HttpCookieAcceptPolicy(pub usize);

impl HttpCookieAcceptPolicy {
    /// `Foundation.HTTPCookie.AcceptPolicy.always`.
    pub const ALWAYS: HttpCookieAcceptPolicy = HttpCookieAcceptPolicy(0);

    /// `Foundation.HTTPCookie.AcceptPolicy.never`.
    pub const NEVER: HttpCookieAcceptPolicy = HttpCookieAcceptPolicy(1);

    /// `Foundation.HTTPCookie.AcceptPolicy.onlyFromMainDocumentDomain`.
    pub const ONLY_FROM_MAIN_DOCUMENT_DOMAIN: HttpCookieAcceptPolicy = HttpCookieAcceptPolicy(2);
}

/// `Foundation.HTTPCookiePropertyKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.HTTPCookiePropertyKey")
)]
pub struct HttpCookiePropertyKey {
    pub(crate) absent: Absent,
}

impl Clone for HttpCookiePropertyKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl HttpCookiePropertyKey {
    /// `Foundation.HTTPCookiePropertyKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> HttpCookiePropertyKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.HTTPCookiePropertyKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> HttpCookiePropertyKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.HTTPCookiePropertyKey.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> HttpCookiePropertyKey {
        platform.never()
    }

    /// `Foundation.HTTPCookiePropertyKey.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "value"))]
    pub fn value(platform: Platform) -> HttpCookiePropertyKey {
        platform.never()
    }

    /// `Foundation.HTTPCookiePropertyKey.originURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "originURL"))]
    pub fn origin_url(platform: Platform) -> HttpCookiePropertyKey {
        platform.never()
    }

    /// `Foundation.HTTPCookiePropertyKey.version`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "version"))]
    pub fn version(platform: Platform) -> HttpCookiePropertyKey {
        platform.never()
    }

    /// `Foundation.HTTPCookiePropertyKey.domain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "domain"))]
    pub fn domain(platform: Platform) -> HttpCookiePropertyKey {
        platform.never()
    }

    /// `Foundation.HTTPCookiePropertyKey.path`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "path"))]
    pub fn path(platform: Platform) -> HttpCookiePropertyKey {
        platform.never()
    }

    /// `Foundation.HTTPCookiePropertyKey.secure`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "secure"))]
    pub fn secure(platform: Platform) -> HttpCookiePropertyKey {
        platform.never()
    }

    /// `Foundation.HTTPCookiePropertyKey.expires`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "expires"))]
    pub fn expires(platform: Platform) -> HttpCookiePropertyKey {
        platform.never()
    }
}
