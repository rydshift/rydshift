// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `Foundation.ProcessInfo.thermalStateDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "thermalStateDidChangeNotification")
    )]
    pub fn thermal_state_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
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

/// `Foundation.ProcessInfo.ThermalState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.ProcessInfo.ThermalState")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ProcessInfoThermalState(pub isize);

impl ProcessInfoThermalState {
    /// `Foundation.ProcessInfo.ThermalState.nominal`.
    pub const NOMINAL: ProcessInfoThermalState = ProcessInfoThermalState(0);

    /// `Foundation.ProcessInfo.ThermalState.fair`.
    pub const FAIR: ProcessInfoThermalState = ProcessInfoThermalState(1);

    /// `Foundation.ProcessInfo.ThermalState.serious`.
    pub const SERIOUS: ProcessInfoThermalState = ProcessInfoThermalState(2);

    /// `Foundation.ProcessInfo.ThermalState.critical`.
    pub const CRITICAL: ProcessInfoThermalState = ProcessInfoThermalState(3);
}

/// `Foundation.Progress`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.Progress"))]
pub struct Progress {
    pub(crate) absent: Absent,
}

impl Clone for Progress {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Progress {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.Progress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<Progress> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &Progress) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Progress {
    /// `Foundation.Progress.estimatedTimeRemaining`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "estimatedTimeRemaining"))]
    pub fn estimated_time_remaining(&self) -> Option<f64> {
        match self.absent {}
    }

    /// Sets `Foundation.Progress.estimatedTimeRemaining`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "estimatedTimeRemaining", set)
    )]
    pub fn set_estimated_time_remaining(&self, value: Option<f64>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Progress.throughput`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "throughput"))]
    pub fn throughput(&self) -> Option<isize> {
        match self.absent {}
    }

    /// Sets `Foundation.Progress.throughput`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "throughput", set))]
    pub fn set_throughput(&self, value: Option<isize>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Progress.fileTotalCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileTotalCount"))]
    pub fn file_total_count(&self) -> Option<isize> {
        match self.absent {}
    }

    /// Sets `Foundation.Progress.fileTotalCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileTotalCount", set))]
    pub fn set_file_total_count(&self, value: Option<isize>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Progress.fileCompletedCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileCompletedCount"))]
    pub fn file_completed_count(&self) -> Option<isize> {
        match self.absent {}
    }

    /// Sets `Foundation.Progress.fileCompletedCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileCompletedCount", set))]
    pub fn set_file_completed_count(&self, value: Option<isize>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Progress.current()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "current()"))]
    pub fn current(platform: Platform) -> Option<Progress> {
        platform.never()
    }

    /// `Foundation.Progress.init(totalUnitCount:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(totalUnitCount:)"))]
    pub fn with_total_unit_count(platform: Platform, unit_count: i64) -> Progress {
        let _ = unit_count;
        platform.never()
    }
}
