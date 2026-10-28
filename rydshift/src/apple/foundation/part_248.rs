// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Process {
    /// `Foundation.Process.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> Process {
        platform.never()
    }

    /// `Foundation.Process.executableURL`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "executableURL", available = "macOS 15.0")
    )]
    pub fn executable_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `Foundation.Process.executableURL`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "executableURL", set, available = "macOS 15.0")
    )]
    pub fn set_executable_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Process.arguments`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "arguments", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn arguments(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `Foundation.Process.arguments`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "arguments",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_arguments(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Process.currentDirectoryURL`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "currentDirectoryURL", available = "macOS 15.0")
    )]
    pub fn current_directory_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `Foundation.Process.currentDirectoryURL`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "currentDirectoryURL", set, available = "macOS 15.0")
    )]
    pub fn set_current_directory_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Process.launchRequirementData`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "launchRequirementData", available = "macOS 15.0")
    )]
    pub fn launch_requirement_data(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// Sets `Foundation.Process.launchRequirementData`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "launchRequirementData", set, available = "macOS 15.0")
    )]
    pub fn set_launch_requirement_data(&self, value: Option<&[u8]>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Process.run()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "run()", throws, available = "macOS 15.0")
    )]
    pub fn run(&self) -> Result<(), Error> {
        match self.absent {}
    }
}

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
