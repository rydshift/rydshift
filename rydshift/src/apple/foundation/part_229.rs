// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsxpcConnection {
    /// `Foundation.NSXPCConnection.init(serviceName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(serviceName:)", available = "macOS 15.0")
    )]
    pub fn with_service_name(platform: Platform, service_name: &str) -> NsxpcConnection {
        let _ = service_name;
        platform.never()
    }

    /// `Foundation.NSXPCConnection.serviceName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "serviceName"))]
    pub fn service_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSXPCConnection.init(machServiceName:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(machServiceName:options:)", available = "macOS 15.0")
    )]
    pub fn with_mach_service_name_options(
        platform: Platform,
        name: &str,
        options: NsxpcConnectionOptions,
    ) -> NsxpcConnection {
        let _ = (name, options);
        platform.never()
    }

    /// `Foundation.NSXPCConnection.init(listenerEndpoint:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(listenerEndpoint:)"))]
    pub fn with_listener_endpoint(
        platform: Platform,
        endpoint: &NsxpcListenerEndpoint,
    ) -> NsxpcConnection {
        let _ = endpoint;
        platform.never()
    }

    /// `Foundation.NSXPCConnection.endpoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endpoint"))]
    pub fn endpoint(&self) -> NsxpcListenerEndpoint {
        match self.absent {}
    }

    /// `Foundation.NSXPCConnection.exportedInterface`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "exportedInterface"))]
    pub fn exported_interface(&self) -> Option<NsxpcInterface> {
        match self.absent {}
    }

    /// Sets `Foundation.NSXPCConnection.exportedInterface`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "exportedInterface", set))]
    pub fn set_exported_interface(&self, value: Option<&NsxpcInterface>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSXPCConnection.remoteObjectInterface`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "remoteObjectInterface"))]
    pub fn remote_object_interface(&self) -> Option<NsxpcInterface> {
        match self.absent {}
    }

    /// Sets `Foundation.NSXPCConnection.remoteObjectInterface`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "remoteObjectInterface", set)
    )]
    pub fn set_remote_object_interface(&self, value: Option<&NsxpcInterface>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSXPCConnection.resume()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resume()"))]
    pub fn resume(&self) {
        match self.absent {}
    }
}
