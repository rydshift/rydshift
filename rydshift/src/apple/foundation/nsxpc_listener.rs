// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `Foundation.NSXPCListenerEndpoint`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSXPCListenerEndpoint")
)]
pub struct NsxpcListenerEndpoint {
    pub(crate) absent: Absent,
}

impl Clone for NsxpcListenerEndpoint {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsxpcListenerEndpoint {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSXPCListenerEndpoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsxpcListenerEndpoint> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsxpcListenerEndpoint) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsxpcListenerEndpoint {
    /// `Foundation.NSXPCListenerEndpoint.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsxpcListenerEndpoint> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSXPCListenerEndpoint.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsxpcListenerEndpoint {
        platform.never()
    }

    /// `Foundation.NSXPCListenerEndpoint.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSXPCListenerEndpoint.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NumberFormatStyleConfiguration.DecimalSeparatorDisplayStrategy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "Foundation.NumberFormatStyleConfiguration.DecimalSeparatorDisplayStrategy"
    )
)]
pub struct NumberFormatStyleConfigurationDecimalSeparatorDisplayStrategy {
    pub(crate) absent: Absent,
}

impl Clone for NumberFormatStyleConfigurationDecimalSeparatorDisplayStrategy {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NumberFormatStyleConfigurationDecimalSeparatorDisplayStrategy {
    /// `Foundation.NumberFormatStyleConfiguration.DecimalSeparatorDisplayStrategy.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(
        platform: Platform,
    ) -> NumberFormatStyleConfigurationDecimalSeparatorDisplayStrategy {
        platform.never()
    }

    /// `Foundation.NumberFormatStyleConfiguration.DecimalSeparatorDisplayStrategy.always`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "always"))]
    pub fn always(
        platform: Platform,
    ) -> NumberFormatStyleConfigurationDecimalSeparatorDisplayStrategy {
        platform.never()
    }

    /// `Foundation.NumberFormatStyleConfiguration.DecimalSeparatorDisplayStrategy.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NumberFormatStyleConfiguration.DecimalSeparatorDisplayStrategy.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}
