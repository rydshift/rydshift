// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `Foundation.HTTPCookieStorage`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.HTTPCookieStorage"))]
pub struct HttpCookieStorage {
    absent: Absent,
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

impl HttpCookieStorage {
    /// `Foundation.HTTPCookieStorage.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(platform: Platform) -> HttpCookieStorage {
        platform.never()
    }

    /// `Foundation.HTTPCookieStorage.sharedCookieStorage(forGroupContainerIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "sharedCookieStorage(forGroupContainerIdentifier:)")
    )]
    pub fn shared_cookie_storage(platform: Platform, identifier: &str) -> HttpCookieStorage {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.HTTPCookieStorage.cookies`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cookies"))]
    pub fn cookies(&self) -> Option<Vec<HttpCookie>> {
        match self.absent {}
    }

    /// `Foundation.HTTPCookieStorage.setCookie(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setCookie(_:)"))]
    pub fn set_cookie(&self, cookie: &HttpCookie) {
        let _ = cookie;
        match self.absent {}
    }

    /// `Foundation.HTTPCookieStorage.deleteCookie(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteCookie(_:)"))]
    pub fn delete_cookie(&self, cookie: &HttpCookie) {
        let _ = cookie;
        match self.absent {}
    }

    /// `Foundation.HTTPCookieStorage.removeCookies(since:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeCookies(since:)"))]
    pub fn remove_cookies(&self, date: &Date) {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.HTTPCookieStorage.cookies(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cookies(for:)"))]
    pub fn cookies_for(&self, url: &Url) -> Option<Vec<HttpCookie>> {
        let _ = url;
        match self.absent {}
    }

    /// `Foundation.HTTPCookieStorage.setCookies(_:for:mainDocumentURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setCookies(_:for:mainDocumentURL:)")
    )]
    pub fn set_cookies(
        &self,
        cookies: &[&HttpCookie],
        url: Option<&Url>,
        main_document_url: Option<&Url>,
    ) {
        let _ = (cookies, url, main_document_url);
        match self.absent {}
    }

    /// `Foundation.HTTPCookieStorage.cookieAcceptPolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cookieAcceptPolicy"))]
    pub fn cookie_accept_policy(&self) -> HttpCookieAcceptPolicy {
        match self.absent {}
    }

    /// Sets `Foundation.HTTPCookieStorage.cookieAcceptPolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cookieAcceptPolicy", set))]
    pub fn set_cookie_accept_policy(&self, value: HttpCookieAcceptPolicy) {
        let _ = value;
        match self.absent {}
    }
}

impl HttpCookieStorage {
    /// `Foundation.HTTPCookieStorage.sortedCookies(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sortedCookies(using:)"))]
    pub fn sorted_cookies(&self, sort_order: &[&NsSortDescriptor]) -> Vec<HttpCookie> {
        let _ = sort_order;
        match self.absent {}
    }

    /// `Foundation.HTTPCookieStorage.storeCookies(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "storeCookies(_:for:)"))]
    pub fn store_cookies(&self, cookies: &[&HttpCookie], task: &UrlSessionTask) {
        let _ = (cookies, task);
        match self.absent {}
    }

    /// `Foundation.HTTPCookieStorage.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> HttpCookieStorage {
        platform.never()
    }
}

/// `Foundation.HTTPURLResponse`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.HTTPURLResponse"))]
pub struct HttpurlResponse {
    absent: Absent,
}

impl Clone for HttpurlResponse {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl HttpurlResponse {
    /// The value as a `Foundation.URLResponse`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_url_response(&self) -> UrlResponse {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.HTTPURLResponse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<HttpurlResponse> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &HttpurlResponse) -> bool {
        let _ = other;
        match self.absent {}
    }
}
