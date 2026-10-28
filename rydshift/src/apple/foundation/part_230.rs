// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsxpcConnectionOptions {
    /// `Foundation.NSXPCConnection.Options.privileged`.
    pub const PRIVILEGED: NsxpcConnectionOptions = NsxpcConnectionOptions(4096);
}

impl std::ops::BitOr for NsxpcConnectionOptions {
    type Output = NsxpcConnectionOptions;

    fn bitor(self, other: NsxpcConnectionOptions) -> NsxpcConnectionOptions {
        NsxpcConnectionOptions(self.0 | other.0)
    }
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

impl NsxpcInterface {
    /// `Foundation.NSXPCInterface.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsxpcInterface {
        platform.never()
    }
}

/// `Foundation.NSXPCListener`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSXPCListener"))]
pub struct NsxpcListener {
    pub(crate) absent: Absent,
}

impl Clone for NsxpcListener {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsxpcListener {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSXPCListener`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsxpcListener> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsxpcListener) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsxpcListener {
    /// `Foundation.NSXPCListener.service()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "service()"))]
    pub fn service(platform: Platform) -> NsxpcListener {
        platform.never()
    }

    /// `Foundation.NSXPCListener.anonymous()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "anonymous()"))]
    pub fn anonymous(platform: Platform) -> NsxpcListener {
        platform.never()
    }

    /// `Foundation.NSXPCListener.init(machServiceName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(machServiceName:)", available = "macOS 15.0")
    )]
    pub fn with_mach_service_name(platform: Platform, name: &str) -> NsxpcListener {
        let _ = name;
        platform.never()
    }

    /// `Foundation.NSXPCListener.endpoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endpoint"))]
    pub fn endpoint(&self) -> NsxpcListenerEndpoint {
        match self.absent {}
    }

    /// `Foundation.NSXPCListener.resume()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resume()"))]
    pub fn resume(&self) {
        match self.absent {}
    }

    /// `Foundation.NSXPCListener.suspend()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "suspend()"))]
    pub fn suspend(&self) {
        match self.absent {}
    }

    /// `Foundation.NSXPCListener.activate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "activate()"))]
    pub fn activate(&self) {
        match self.absent {}
    }

    /// `Foundation.NSXPCListener.invalidate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidate()"))]
    pub fn invalidate(&self) {
        match self.absent {}
    }

    /// `Foundation.NSXPCListener.setConnectionCodeSigningRequirement(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "setConnectionCodeSigningRequirement(_:)",
            available = "macOS 15.0"
        )
    )]
    pub fn set_connection_code_signing_requirement(&self, requirement: &str) {
        let _ = requirement;
        match self.absent {}
    }

    /// `Foundation.NSXPCListener.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsxpcListener {
        platform.never()
    }
}
