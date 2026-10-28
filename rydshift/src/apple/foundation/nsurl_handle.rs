// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSURLHandle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSURLHandle",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsurlHandle {
    pub(crate) absent: Absent,
}

impl Clone for NsurlHandle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsurlHandle {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSURLHandle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsurlHandle> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsurlHandle) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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

    /// `Foundation.NSURLQueryItem.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSURLQueryItem.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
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
