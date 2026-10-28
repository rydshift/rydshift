// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.URLCache`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.URLCache"))]
pub struct UrlCache {
    pub(crate) absent: Absent,
}

impl Clone for UrlCache {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlCache {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.URLCache`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlCache> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlCache) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UrlCache {
    /// `Foundation.URLCache.init(memoryCapacity:diskCapacity:directory:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(memoryCapacity:diskCapacity:directory:)")
    )]
    pub fn with_memory_capacity_disk_capacity_directory(
        platform: Platform,
        memory_capacity: isize,
        disk_capacity: isize,
        directory: Option<&Url>,
    ) -> UrlCache {
        let _ = (memory_capacity, disk_capacity, directory);
        platform.never()
    }

    /// `Foundation.URLCache.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(platform: Platform) -> UrlCache {
        platform.never()
    }

    /// Sets `Foundation.URLCache.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared", set))]
    pub fn set_shared(platform: Platform, value: &UrlCache) {
        let _ = value;
        platform.never()
    }

    /// `Foundation.URLCache.cachedResponse(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cachedResponse(for:)"))]
    pub fn cached_response(&self, request: &UrlRequest) -> Option<CachedUrlResponse> {
        let _ = request;
        match self.absent {}
    }

    /// `Foundation.URLCache.storeCachedResponse(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "storeCachedResponse(_:for:)"))]
    pub fn store_cached_response_for_url_request(
        &self,
        cached_response: &CachedUrlResponse,
        request: &UrlRequest,
    ) {
        let _ = (cached_response, request);
        match self.absent {}
    }

    /// `Foundation.URLCache.removeCachedResponse(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeCachedResponse(for:)"))]
    pub fn remove_cached_response_for_url_request(&self, request: &UrlRequest) {
        let _ = request;
        match self.absent {}
    }

    /// `Foundation.URLCache.removeAllCachedResponses()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllCachedResponses()"))]
    pub fn remove_all_cached_responses(&self) {
        match self.absent {}
    }

    /// `Foundation.URLCache.removeCachedResponses(since:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeCachedResponses(since:)")
    )]
    pub fn remove_cached_responses(&self, date: &Date) {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.URLCache.memoryCapacity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "memoryCapacity"))]
    pub fn memory_capacity(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.URLCache.memoryCapacity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "memoryCapacity", set))]
    pub fn set_memory_capacity(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }
}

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
