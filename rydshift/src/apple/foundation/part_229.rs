// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Process {
    /// `Foundation.Process.interrupt()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "interrupt()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn interrupt(&self) {
        match self.absent {}
    }

    /// `Foundation.Process.terminate()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "terminate()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn terminate(&self) {
        match self.absent {}
    }

    /// `Foundation.Process.suspend()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "suspend()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn suspend(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Process.resume()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "resume()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn resume(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Process.processIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "processIdentifier",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn process_identifier(&self) -> i32 {
        match self.absent {}
    }

    /// `Foundation.Process.isRunning`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isRunning", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn is_running(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Process.terminationStatus`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "terminationStatus",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn termination_status(&self) -> i32 {
        match self.absent {}
    }

    /// `Foundation.Process.qualityOfService`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "qualityOfService",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn quality_of_service(&self) -> QualityOfService {
        match self.absent {}
    }

    /// Sets `Foundation.Process.qualityOfService`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "qualityOfService",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_quality_of_service(&self, value: QualityOfService) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Process.waitUntilExit()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "waitUntilExit()",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn wait_until_exit(&self) {
        match self.absent {}
    }
}

/// `Foundation.ProcessInfo`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.ProcessInfo"))]
pub struct ProcessInfo {
    absent: Absent,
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
