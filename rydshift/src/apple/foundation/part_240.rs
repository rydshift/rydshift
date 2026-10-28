// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl Nsuuid {
    /// `Foundation.NSUUID.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Nsuuid {
        platform.never()
    }

    /// `Foundation.NSUUID.init(uuidString:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(uuidString:)"))]
    pub fn with_uuid_string(platform: Platform, string: &str) -> Option<Nsuuid> {
        let _ = string;
        platform.never()
    }

    /// `Foundation.NSUUID.compare(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:)"))]
    pub fn compare(&self, other_uuid: &Uuid) -> ComparisonResult {
        let _ = other_uuid;
        match self.absent {}
    }

    /// `Foundation.NSUUID.uuidString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "uuidString"))]
    pub fn uuid_string(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSUUID.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<Nsuuid> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSUUID.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSUUID.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSXPCCoder`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSXPCCoder"))]
pub struct NsxpcCoder {
    pub(crate) absent: Absent,
}

impl Clone for NsxpcCoder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsxpcCoder {
    /// The value as a `Foundation.NSCoder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_coder(&self) -> NsCoder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSXPCCoder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsxpcCoder> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsxpcCoder) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsxpcCoder {
    /// `Foundation.NSXPCCoder.connection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "connection"))]
    pub fn connection(&self) -> Option<NsxpcConnection> {
        match self.absent {}
    }

    /// `Foundation.NSXPCCoder.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsxpcCoder {
        platform.never()
    }
}
