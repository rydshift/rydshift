// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlAuthenticationChallenge {
    /// `Foundation.URLAuthenticationChallenge.init(authenticationChallenge:sender:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(authenticationChallenge:sender:)")
    )]
    pub fn with_authentication_challenge_sender(
        platform: Platform,
        challenge: &UrlAuthenticationChallenge,
        sender: &AnyUrlAuthenticationChallengeSender,
    ) -> UrlAuthenticationChallenge {
        let _ = (challenge, sender);
        platform.never()
    }

    /// `Foundation.URLAuthenticationChallenge.protectionSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "protectionSpace"))]
    pub fn protection_space(&self) -> UrlProtectionSpace {
        match self.absent {}
    }

    /// `Foundation.URLAuthenticationChallenge.proposedCredential`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "proposedCredential"))]
    pub fn proposed_credential(&self) -> Option<UrlCredential> {
        match self.absent {}
    }

    /// `Foundation.URLAuthenticationChallenge.previousFailureCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "previousFailureCount"))]
    pub fn previous_failure_count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.URLAuthenticationChallenge.failureResponse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "failureResponse"))]
    pub fn failure_response(&self) -> Option<UrlResponse> {
        match self.absent {}
    }

    /// `Foundation.URLAuthenticationChallenge.sender`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sender"))]
    pub fn sender(&self) -> Option<AnyUrlAuthenticationChallengeSender> {
        match self.absent {}
    }

    /// `Foundation.URLAuthenticationChallenge.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UrlAuthenticationChallenge> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.URLAuthenticationChallenge.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UrlAuthenticationChallenge {
        platform.never()
    }

    /// `Foundation.URLAuthenticationChallenge.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.URLAuthenticationChallenge.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `any Foundation.URLAuthenticationChallengeSender`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.URLAuthenticationChallengeSender")
)]
pub struct AnyUrlAuthenticationChallengeSender {
    pub(crate) absent: Absent,
}

impl Clone for AnyUrlAuthenticationChallengeSender {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUrlAuthenticationChallengeSender {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUrlAuthenticationChallengeSender) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
