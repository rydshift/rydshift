// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsurlHandle {
    /// `Foundation.NSURLHandle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsurlHandle {
        platform.never()
    }
}

/// `Foundation.NSURLQueryItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSURLQueryItem"))]
pub struct NsurlQueryItem {
    pub(crate) absent: Absent,
}

impl Clone for NsurlQueryItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsurlQueryItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSURLQueryItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsurlQueryItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsurlQueryItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsurlQueryItem {
    /// `Foundation.NSURLQueryItem.init(name:value:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:value:)"))]
    pub fn with_name_value(platform: Platform, name: &str, value: Option<&str>) -> NsurlQueryItem {
        let _ = (name, value);
        platform.never()
    }

    /// `Foundation.NSURLQueryItem.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSURLQueryItem.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value"))]
    pub fn value(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURLQueryItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsurlQueryItem> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSURLQueryItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsurlQueryItem {
        platform.never()
    }
}

/// `Foundation.NSURLRequest`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSURLRequest"))]
pub struct NsurlRequest {
    pub(crate) absent: Absent,
}

impl Clone for NsurlRequest {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsurlRequest {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSURLRequest`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsurlRequest> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsurlRequest) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsurlRequest {
    /// `Foundation.NSURLRequest.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }

    /// `Foundation.NSURLRequest.init(url:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(url:)"))]
    pub fn with_url(platform: Platform, url: &Url) -> NsurlRequest {
        let _ = url;
        platform.never()
    }

    /// `Foundation.NSURLRequest.init(url:cachePolicy:timeoutInterval:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(url:cachePolicy:timeoutInterval:)")
    )]
    pub fn with_url_cache_policy_timeout_interval(
        platform: Platform,
        url: &Url,
        cache_policy: NsurlRequestCachePolicy,
        timeout_interval: f64,
    ) -> NsurlRequest {
        let _ = (url, cache_policy, timeout_interval);
        platform.never()
    }

    /// `Foundation.NSURLRequest.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.cachePolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cachePolicy"))]
    pub fn cache_policy(&self) -> NsurlRequestCachePolicy {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.timeoutInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeoutInterval"))]
    pub fn timeout_interval(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.mainDocumentURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mainDocumentURL"))]
    pub fn main_document_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.networkServiceType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "networkServiceType"))]
    pub fn network_service_type(&self) -> NsurlRequestNetworkServiceType {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.allowsCellularAccess`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsCellularAccess"))]
    pub fn allows_cellular_access(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.allowsExpensiveNetworkAccess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsExpensiveNetworkAccess")
    )]
    pub fn allows_expensive_network_access(&self) -> bool {
        match self.absent {}
    }
}
