// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl ProcessInfo {
    /// `Foundation.ProcessInfo.userName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "userName", available = "macOS 15.0")
    )]
    pub fn user_name(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.fullUserName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "fullUserName", available = "macOS 15.0")
    )]
    pub fn full_user_name(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.thermalState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "thermalState"))]
    pub fn thermal_state(&self) -> ProcessInfoThermalState {
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.isLowPowerModeEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLowPowerModeEnabled"))]
    pub fn is_low_power_mode_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.isMacCatalystApp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMacCatalystApp"))]
    pub fn is_mac_catalyst_app(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.isiOSAppOnMac`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isiOSAppOnMac"))]
    pub fn isi_os_app_on_mac(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.isiOSAppOnVision`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isiOSAppOnVision",
            available = "macOS 26.1, iOS 26.1, macCatalyst 26.1"
        )
    )]
    pub fn isi_os_app_on_vision(&self, since: Since26_1) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.performExpiringActivity(withReason:using:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "performExpiringActivity(withReason:using:)",
            available = "iOS 18.0, macCatalyst 18.0",
            callback = "hopped"
        )
    )]
    pub fn perform_expiring_activity(&self, reason: &str, block: Box<dyn FnMut(bool)>) {
        let _ = (reason, block);
        match self.absent {}
    }

    /// `Foundation.ProcessInfo.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> ProcessInfo {
        platform.never()
    }
}

/// `Foundation.ProcessInfo.ActivityOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.ProcessInfo.ActivityOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ProcessInfoActivityOptions(pub u64);

impl ProcessInfoActivityOptions {
    /// `Foundation.ProcessInfo.ActivityOptions.idleDisplaySleepDisabled`.
    pub const IDLE_DISPLAY_SLEEP_DISABLED: ProcessInfoActivityOptions =
        ProcessInfoActivityOptions(1099511627776);

    /// `Foundation.ProcessInfo.ActivityOptions.idleSystemSleepDisabled`.
    pub const IDLE_SYSTEM_SLEEP_DISABLED: ProcessInfoActivityOptions =
        ProcessInfoActivityOptions(1048576);

    /// `Foundation.ProcessInfo.ActivityOptions.suddenTerminationDisabled`.
    pub const SUDDEN_TERMINATION_DISABLED: ProcessInfoActivityOptions =
        ProcessInfoActivityOptions(16384);

    /// `Foundation.ProcessInfo.ActivityOptions.automaticTerminationDisabled`.
    pub const AUTOMATIC_TERMINATION_DISABLED: ProcessInfoActivityOptions =
        ProcessInfoActivityOptions(32768);

    /// `Foundation.ProcessInfo.ActivityOptions.animationTrackingEnabled`.
    pub const ANIMATION_TRACKING_ENABLED: ProcessInfoActivityOptions =
        ProcessInfoActivityOptions(35184372088832);

    /// `Foundation.ProcessInfo.ActivityOptions.trackingEnabled`.
    pub const TRACKING_ENABLED: ProcessInfoActivityOptions =
        ProcessInfoActivityOptions(70368744177664);

    /// `Foundation.ProcessInfo.ActivityOptions.userInitiated`.
    pub const USER_INITIATED: ProcessInfoActivityOptions = ProcessInfoActivityOptions(16777215);

    /// `Foundation.ProcessInfo.ActivityOptions.userInitiatedAllowingIdleSystemSleep`.
    pub const USER_INITIATED_ALLOWING_IDLE_SYSTEM_SLEEP: ProcessInfoActivityOptions =
        ProcessInfoActivityOptions(15728639);

    /// `Foundation.ProcessInfo.ActivityOptions.background`.
    pub const BACKGROUND: ProcessInfoActivityOptions = ProcessInfoActivityOptions(255);

    /// `Foundation.ProcessInfo.ActivityOptions.latencyCritical`.
    pub const LATENCY_CRITICAL: ProcessInfoActivityOptions =
        ProcessInfoActivityOptions(1095216660480);

    /// `Foundation.ProcessInfo.ActivityOptions.userInteractive`.
    pub const USER_INTERACTIVE: ProcessInfoActivityOptions =
        ProcessInfoActivityOptions(1095233437695);
}

impl std::ops::BitOr for ProcessInfoActivityOptions {
    type Output = ProcessInfoActivityOptions;

    fn bitor(self, other: ProcessInfoActivityOptions) -> ProcessInfoActivityOptions {
        ProcessInfoActivityOptions(self.0 | other.0)
    }
}
