// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Process {
    /// `Foundation.Process.didTerminateNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "didTerminateNotification",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn did_terminate_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }
}

/// `Foundation.ProcessInfo`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.ProcessInfo"))]
pub struct ProcessInfo {
    pub(crate) absent: Absent,
}

impl Clone for ProcessInfo {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ProcessInfo {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.ProcessInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<ProcessInfo> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &ProcessInfo) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl ProcessInfo {
    /// `Foundation.ProcessInfo.processInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "processInfo"))]
    pub fn the_process_info(platform: Platform) -> ProcessInfo {
        platform.never()
    }

    /// `Foundation.ProcessInfo.arguments`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arguments"))]
    pub fn arguments(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.hostName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hostName"))]
    pub fn host_name(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.processName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "processName"))]
    pub fn process_name(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.ProcessInfo.processName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "processName", set))]
    pub fn set_process_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.processIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "processIdentifier"))]
    pub fn process_identifier(&self) -> i32 {
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.globallyUniqueString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "globallyUniqueString"))]
    pub fn globally_unique_string(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.operatingSystemVersionString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "operatingSystemVersionString")
    )]
    pub fn operating_system_version_string(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.operatingSystemVersion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "operatingSystemVersion"))]
    pub fn operating_system_version(&self) -> OperatingSystemVersion {
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.processorCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "processorCount"))]
    pub fn processor_count(&self) -> isize {
        match self.absent {}
    }
}

impl ProcessInfo {
    /// `Foundation.ProcessInfo.activeProcessorCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "activeProcessorCount"))]
    pub fn active_processor_count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.physicalMemory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "physicalMemory"))]
    pub fn physical_memory(&self) -> u64 {
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.isOperatingSystemAtLeast(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isOperatingSystemAtLeast(_:)")
    )]
    pub fn is_operating_system_at_least(&self, version: OperatingSystemVersion) -> bool {
        let _ = version;
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.systemUptime`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "systemUptime"))]
    pub fn system_uptime(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.disableSuddenTermination()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "disableSuddenTermination()", available = "macOS 15.0")
    )]
    pub fn disable_sudden_termination(&self) {
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.enableSuddenTermination()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "enableSuddenTermination()", available = "macOS 15.0")
    )]
    pub fn enable_sudden_termination(&self) {
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.disableAutomaticTermination(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "disableAutomaticTermination(_:)", available = "macOS 15.0")
    )]
    pub fn disable_automatic_termination(&self, reason: &str) {
        let _ = reason;
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.enableAutomaticTermination(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "enableAutomaticTermination(_:)", available = "macOS 15.0")
    )]
    pub fn enable_automatic_termination(&self, reason: &str) {
        let _ = reason;
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.automaticTerminationSupportEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "automaticTerminationSupportEnabled",
            available = "macOS 15.0"
        )
    )]
    pub fn automatic_termination_support_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.ProcessInfo.automaticTerminationSupportEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "automaticTerminationSupportEnabled",
            set,
            available = "macOS 15.0"
        )
    )]
    pub fn set_automatic_termination_support_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
