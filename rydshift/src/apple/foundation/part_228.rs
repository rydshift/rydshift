// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsurlRequest {
    /// `Foundation.NSURLRequest.allowsConstrainedNetworkAccess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsConstrainedNetworkAccess")
    )]
    pub fn allows_constrained_network_access(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.allowsUltraConstrainedNetworkAccess`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "allowsUltraConstrainedNetworkAccess",
            available = "macOS 26.1, iOS 26.1, macCatalyst 26.1"
        )
    )]
    pub fn allows_ultra_constrained_network_access(&self, since: Since26_1) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.assumesHTTP3Capable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "assumesHTTP3Capable"))]
    pub fn assumes_http3_capable(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.attribution`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attribution"))]
    pub fn attribution(&self) -> NsurlRequestAttribution {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.requiresDNSSECValidation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requiresDNSSECValidation"))]
    pub fn requires_dnssec_validation(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.allowsPersistentDNS`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsPersistentDNS"))]
    pub fn allows_persistent_dns(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.cookiePartitionIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "cookiePartitionIdentifier",
            available = "macOS 15.2, iOS 18.2, macCatalyst 18.2"
        )
    )]
    pub fn cookie_partition_identifier(
        &self,
        since: SinceMacos15_2Ios18_2Catalyst18_2,
    ) -> Option<String> {
        let _ = since;
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsurlRequest> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSURLRequest.httpMethod`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpMethod"))]
    pub fn http_method(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.value(forHTTPHeaderField:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "value(forHTTPHeaderField:)"))]
    pub fn value(&self, field: &str) -> Option<String> {
        let _ = field;
        match self.absent {}
    }
}

impl NsurlRequest {
    /// `Foundation.NSURLRequest.httpBody`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpBody"))]
    pub fn http_body(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.httpBodyStream`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpBodyStream"))]
    pub fn http_body_stream(&self) -> Option<InputStream> {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.httpShouldHandleCookies`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "httpShouldHandleCookies"))]
    pub fn http_should_handle_cookies(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSURLRequest.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsurlRequest {
        platform.never()
    }
}

/// `Foundation.NSURLRequest.Attribution`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSURLRequest.Attribution")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsurlRequestAttribution(pub usize);

impl NsurlRequestAttribution {
    /// `Foundation.NSURLRequest.Attribution.developer`.
    pub const DEVELOPER: NsurlRequestAttribution = NsurlRequestAttribution(0);

    /// `Foundation.NSURLRequest.Attribution.user`.
    pub const USER: NsurlRequestAttribution = NsurlRequestAttribution(1);
}

/// `Foundation.NSURLRequest.CachePolicy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSURLRequest.CachePolicy")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsurlRequestCachePolicy(pub usize);

impl NsurlRequestCachePolicy {
    /// `Foundation.NSURLRequest.CachePolicy.useProtocolCachePolicy`.
    pub const USE_PROTOCOL_CACHE_POLICY: NsurlRequestCachePolicy = NsurlRequestCachePolicy(0);

    /// `Foundation.NSURLRequest.CachePolicy.reloadIgnoringLocalCacheData`.
    pub const RELOAD_IGNORING_LOCAL_CACHE_DATA: NsurlRequestCachePolicy =
        NsurlRequestCachePolicy(1);

    /// `Foundation.NSURLRequest.CachePolicy.reloadIgnoringLocalAndRemoteCacheData`.
    pub const RELOAD_IGNORING_LOCAL_AND_REMOTE_CACHE_DATA: NsurlRequestCachePolicy =
        NsurlRequestCachePolicy(4);

    /// `Foundation.NSURLRequest.CachePolicy.returnCacheDataElseLoad`.
    pub const RETURN_CACHE_DATA_ELSE_LOAD: NsurlRequestCachePolicy = NsurlRequestCachePolicy(2);

    /// `Foundation.NSURLRequest.CachePolicy.returnCacheDataDontLoad`.
    pub const RETURN_CACHE_DATA_DONT_LOAD: NsurlRequestCachePolicy = NsurlRequestCachePolicy(3);

    /// `Foundation.NSURLRequest.CachePolicy.reloadRevalidatingCacheData`.
    pub const RELOAD_REVALIDATING_CACHE_DATA: NsurlRequestCachePolicy = NsurlRequestCachePolicy(5);
}

/// `Foundation.NSURLRequest.NetworkServiceType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSURLRequest.NetworkServiceType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsurlRequestNetworkServiceType(pub usize);

impl NsurlRequestNetworkServiceType {
    /// `Foundation.NSURLRequest.NetworkServiceType.default`.
    pub const DEFAULT: NsurlRequestNetworkServiceType = NsurlRequestNetworkServiceType(0);

    /// `Foundation.NSURLRequest.NetworkServiceType.video`.
    pub const VIDEO: NsurlRequestNetworkServiceType = NsurlRequestNetworkServiceType(2);

    /// `Foundation.NSURLRequest.NetworkServiceType.background`.
    pub const BACKGROUND: NsurlRequestNetworkServiceType = NsurlRequestNetworkServiceType(3);

    /// `Foundation.NSURLRequest.NetworkServiceType.voice`.
    pub const VOICE: NsurlRequestNetworkServiceType = NsurlRequestNetworkServiceType(4);

    /// `Foundation.NSURLRequest.NetworkServiceType.responsiveData`.
    pub const RESPONSIVE_DATA: NsurlRequestNetworkServiceType = NsurlRequestNetworkServiceType(6);

    /// `Foundation.NSURLRequest.NetworkServiceType.avStreaming`.
    pub const AV_STREAMING: NsurlRequestNetworkServiceType = NsurlRequestNetworkServiceType(8);

    /// `Foundation.NSURLRequest.NetworkServiceType.responsiveAV`.
    pub const RESPONSIVE_AV: NsurlRequestNetworkServiceType = NsurlRequestNetworkServiceType(9);

    /// `Foundation.NSURLRequest.NetworkServiceType.callSignaling`.
    pub const CALL_SIGNALING: NsurlRequestNetworkServiceType = NsurlRequestNetworkServiceType(11);
}

/// `Foundation.NSUUID`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSUUID"))]
pub struct Nsuuid {
    pub(crate) absent: Absent,
}

impl Clone for Nsuuid {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Nsuuid {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSUUID`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<Nsuuid> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &Nsuuid) -> bool {
        let _ = other;
        match self.absent {}
    }
}
