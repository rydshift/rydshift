// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl HttpCookiePropertyKey {
    /// `Foundation.HTTPCookiePropertyKey.comment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "comment"))]
    pub fn comment(platform: Platform) -> HttpCookiePropertyKey {
        platform.never()
    }

    /// `Foundation.HTTPCookiePropertyKey.commentURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "commentURL"))]
    pub fn comment_url(platform: Platform) -> HttpCookiePropertyKey {
        platform.never()
    }

    /// `Foundation.HTTPCookiePropertyKey.discard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "discard"))]
    pub fn discard(platform: Platform) -> HttpCookiePropertyKey {
        platform.never()
    }

    /// `Foundation.HTTPCookiePropertyKey.maximumAge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "maximumAge"))]
    pub fn maximum_age(platform: Platform) -> HttpCookiePropertyKey {
        platform.never()
    }

    /// `Foundation.HTTPCookiePropertyKey.port`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "port"))]
    pub fn port(platform: Platform) -> HttpCookiePropertyKey {
        platform.never()
    }

    /// `Foundation.HTTPCookiePropertyKey.setByJavaScript`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "setByJavaScript",
            available = "macOS 15.2, iOS 18.2, macCatalyst 18.2"
        )
    )]
    pub fn set_by_java_script(
        platform: Platform,
        since: SinceMacos15_2Ios18_2Catalyst18_2,
    ) -> HttpCookiePropertyKey {
        let _ = since;
        platform.never()
    }

    /// `Foundation.HTTPCookiePropertyKey.sameSitePolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sameSitePolicy"))]
    pub fn same_site_policy(platform: Platform) -> HttpCookiePropertyKey {
        platform.never()
    }
}

/// `Foundation.HTTPCookieStorage`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.HTTPCookieStorage"))]
pub struct HttpCookieStorage {
    pub(crate) absent: Absent,
}

impl Clone for HttpCookieStorage {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl HttpCookieStorage {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.HTTPCookieStorage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<HttpCookieStorage> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &HttpCookieStorage) -> bool {
        let _ = other;
        match self.absent {}
    }
}
