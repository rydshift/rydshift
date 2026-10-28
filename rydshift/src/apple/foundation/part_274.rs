// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlProtocol {
    /// `Foundation.URLProtocol.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UrlProtocol {
        platform.never()
    }
}

/// `Foundation.URLQueryItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.URLQueryItem"))]
pub struct UrlQueryItem {
    absent: Absent,
}

impl Clone for UrlQueryItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlQueryItem {
    /// `Foundation.URLQueryItem.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.URLQueryItem.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&mut self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLQueryItem.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value"))]
    pub fn value(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.URLQueryItem.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value", set))]
    pub fn set_value(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLQueryItem.init(name:value:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:value:)"))]
    pub fn with_name_value(platform: Platform, name: &str, value: Option<&str>) -> UrlQueryItem {
        let _ = (name, value);
        platform.never()
    }

    /// `Foundation.URLQueryItem.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.URLQueryItem.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URLQueryItem.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `Foundation.URLRequest`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.URLRequest"))]
pub struct UrlRequest {
    absent: Absent,
}

impl Clone for UrlRequest {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlRequest {
    /// `Foundation.URLRequest.init(url:cachePolicy:timeoutInterval:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(url:cachePolicy:timeoutInterval:)")
    )]
    pub fn with_url_cache_policy_timeout_interval(
        platform: Platform,
        url: &Url,
        cache_policy: NsurlRequestCachePolicy,
        timeout_interval: f64,
    ) -> UrlRequest {
        let _ = (url, cache_policy, timeout_interval);
        platform.never()
    }

    /// `Foundation.URLRequest.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `Foundation.URLRequest.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url", set))]
    pub fn set_url(&mut self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLRequest.cachePolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cachePolicy"))]
    pub fn cache_policy(&self) -> NsurlRequestCachePolicy {
        match self.absent {}
    }

    /// Sets `Foundation.URLRequest.cachePolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cachePolicy", set))]
    pub fn set_cache_policy(&mut self, value: NsurlRequestCachePolicy) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLRequest.timeoutInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeoutInterval"))]
    pub fn timeout_interval(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `Foundation.URLRequest.timeoutInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeoutInterval", set))]
    pub fn set_timeout_interval(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLRequest.mainDocumentURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mainDocumentURL"))]
    pub fn main_document_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `Foundation.URLRequest.mainDocumentURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mainDocumentURL", set))]
    pub fn set_main_document_url(&mut self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLRequest.networkServiceType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "networkServiceType"))]
    pub fn network_service_type(&self) -> NsurlRequestNetworkServiceType {
        match self.absent {}
    }
}
