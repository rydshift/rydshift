// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `Foundation.HTTPCookieStringPolicy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.HTTPCookieStringPolicy")
)]
pub struct HttpCookieStringPolicy {
    pub(crate) absent: Absent,
}

impl Clone for HttpCookieStringPolicy {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
