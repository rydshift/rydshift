// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsValue {
    /// `Foundation.NSValue.init(point:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(point:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_point(platform: Platform, point: CgPoint) -> NsValue {
        let _ = point;
        platform.never()
    }

    /// `Foundation.NSValue.init(size:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(size:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_size(platform: Platform, size: CgSize) -> NsValue {
        let _ = size;
        platform.never()
    }

    /// `Foundation.NSValue.init(rect:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rect:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_rect(platform: Platform, rect: CgRect) -> NsValue {
        let _ = rect;
        platform.never()
    }

    /// `Foundation.NSValue.init(edgeInsets:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(edgeInsets:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_edge_insets(platform: Platform, insets: NsEdgeInsets) -> NsValue {
        let _ = insets;
        platform.never()
    }

    /// `Foundation.NSValue.pointValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "pointValue", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn point_value(&self) -> CgPoint {
        match self.absent {}
    }

    /// `Foundation.NSValue.sizeValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sizeValue", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn size_value(&self) -> CgSize {
        match self.absent {}
    }

    /// `Foundation.NSValue.rectValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "rectValue", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn rect_value(&self) -> CgRect {
        match self.absent {}
    }

    /// `Foundation.NSValue.edgeInsetsValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "edgeInsetsValue",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn edge_insets_value(&self) -> NsEdgeInsets {
        match self.absent {}
    }

    /// `Foundation.NSValue.init(range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(range:)"))]
    pub fn with_range(platform: Platform, range: NsRange) -> NsValue {
        let _ = range;
        platform.never()
    }

    /// `Foundation.NSValue.rangeValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rangeValue"))]
    pub fn range_value(&self) -> NsRange {
        match self.absent {}
    }
}

impl NsValue {
    /// `Foundation.NSValue.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsValue> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSValue.init(nonretainedObject:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nonretainedObject:)"))]
    pub fn with_nonretained_object(platform: Platform, an_object: Option<&NsObject>) -> NsValue {
        let _ = an_object;
        platform.never()
    }

    /// `Foundation.NSValue.isEqual(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(to:)"))]
    pub fn is_equal(&self, value: &NsValue) -> bool {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSValue.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsValue {
        platform.never()
    }

    /// `Foundation.NSValue.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSValue.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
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
