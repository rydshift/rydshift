// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlCache {
    /// `Foundation.URLCache.diskCapacity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "diskCapacity"))]
    pub fn disk_capacity(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.URLCache.diskCapacity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "diskCapacity", set))]
    pub fn set_disk_capacity(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLCache.currentMemoryUsage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentMemoryUsage"))]
    pub fn current_memory_usage(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.URLCache.currentDiskUsage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentDiskUsage"))]
    pub fn current_disk_usage(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.URLCache.storeCachedResponse(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "storeCachedResponse(_:for:)"))]
    pub fn store_cached_response_for_url_session_data_task(
        &self,
        cached_response: &CachedUrlResponse,
        data_task: &UrlSessionDataTask,
    ) {
        let _ = (cached_response, data_task);
        match self.absent {}
    }

    /// `Foundation.URLCache.removeCachedResponse(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeCachedResponse(for:)"))]
    pub fn remove_cached_response_for_url_session_data_task(&self, data_task: &UrlSessionDataTask) {
        let _ = data_task;
        match self.absent {}
    }

    /// `Foundation.URLCache.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UrlCache {
        platform.never()
    }
}

/// `Foundation.URLCache.StoragePolicy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.URLCache.StoragePolicy")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UrlCacheStoragePolicy(pub usize);

impl UrlCacheStoragePolicy {
    /// `Foundation.URLCache.StoragePolicy.allowed`.
    pub const ALLOWED: UrlCacheStoragePolicy = UrlCacheStoragePolicy(0);

    /// `Foundation.URLCache.StoragePolicy.allowedInMemoryOnly`.
    pub const ALLOWED_IN_MEMORY_ONLY: UrlCacheStoragePolicy = UrlCacheStoragePolicy(1);

    /// `Foundation.URLCache.StoragePolicy.notAllowed`.
    pub const NOT_ALLOWED: UrlCacheStoragePolicy = UrlCacheStoragePolicy(2);
}

/// `Foundation.URLComponents`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.URLComponents"))]
pub struct UrlComponents {
    pub(crate) absent: Absent,
}

impl Clone for UrlComponents {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlComponents {
    /// `Foundation.URLComponents.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UrlComponents {
        platform.never()
    }

    /// `Foundation.URLComponents.init(url:resolvingAgainstBaseURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(url:resolvingAgainstBaseURL:)")
    )]
    pub fn with_url_resolving_against_base_url(
        platform: Platform,
        url: &Url,
        resolve: bool,
    ) -> Option<UrlComponents> {
        let _ = (url, resolve);
        platform.never()
    }

    /// `Foundation.URLComponents.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(platform: Platform, string: &str) -> Option<UrlComponents> {
        let _ = string;
        platform.never()
    }

    /// `Foundation.URLComponents.init(string:encodingInvalidCharacters:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(string:encodingInvalidCharacters:)")
    )]
    pub fn with_string_encoding_invalid_characters(
        platform: Platform,
        string: &str,
        encoding_invalid_characters: bool,
    ) -> Option<UrlComponents> {
        let _ = (string, encoding_invalid_characters);
        platform.never()
    }

    /// `Foundation.URLComponents.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.URLComponents.url(relativeTo:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "url(relativeTo:)"))]
    pub fn url_relative_to(&self, base: Option<&Url>) -> Option<Url> {
        let _ = base;
        match self.absent {}
    }

    /// `Foundation.URLComponents.string`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "string"))]
    pub fn string(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLComponents.scheme`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scheme"))]
    pub fn scheme(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.URLComponents.scheme`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scheme", set))]
    pub fn set_scheme(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLComponents.user`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "user"))]
    pub fn user(&self) -> Option<String> {
        match self.absent {}
    }
}
