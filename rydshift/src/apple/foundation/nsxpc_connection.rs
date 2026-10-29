// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsxpcConnection {
    /// `Foundation.NSXPCConnection.suspend()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "suspend()"))]
    pub fn suspend(&self) {
        match self.absent {}
    }

    /// `Foundation.NSXPCConnection.activate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "activate()"))]
    pub fn activate(&self) {
        match self.absent {}
    }

    /// `Foundation.NSXPCConnection.invalidate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidate()"))]
    pub fn invalidate(&self) {
        match self.absent {}
    }

    /// `Foundation.NSXPCConnection.current()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "current()"))]
    pub fn current(platform: Platform) -> Option<NsxpcConnection> {
        platform.never()
    }

    /// `Foundation.NSXPCConnection.setCodeSigningRequirement(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setCodeSigningRequirement(_:)", available = "macOS 15.0")
    )]
    pub fn set_code_signing_requirement(&self, requirement: &str) {
        let _ = requirement;
        match self.absent {}
    }

    /// `Foundation.NSXPCConnection.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsxpcConnection {
        platform.never()
    }
}

/// `Foundation.NSXPCConnection.Options`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSXPCConnection.Options", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsxpcConnectionOptions(pub usize);

impl std::ops::BitOr for NsxpcConnectionOptions {
    type Output = NsxpcConnectionOptions;

    fn bitor(self, other: NsxpcConnectionOptions) -> NsxpcConnectionOptions {
        NsxpcConnectionOptions(self.0 | other.0)
    }
}

impl NsxpcConnectionOptions {
    /// `Foundation.NSXPCConnection.Options.privileged`.
    pub const PRIVILEGED: NsxpcConnectionOptions = NsxpcConnectionOptions(4096);
}

/// `Foundation.NSXPCInterface`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSXPCInterface"))]
pub struct NsxpcInterface {
    pub(crate) absent: Absent,
}

impl Clone for NsxpcInterface {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsxpcInterface {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSXPCInterface`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsxpcInterface> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsxpcInterface) -> bool {
        let _ = other;
        match self.absent {}
    }
}
