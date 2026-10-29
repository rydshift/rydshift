// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `Foundation.NSXPCConnection`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSXPCConnection"))]
pub struct NsxpcConnection {
    pub(crate) absent: Absent,
}

impl Clone for NsxpcConnection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsxpcConnection {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSXPCConnection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsxpcConnection> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsxpcConnection) -> bool {
        let _ = other;
        match self.absent {}
    }
}
