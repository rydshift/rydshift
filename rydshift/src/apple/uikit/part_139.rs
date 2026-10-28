// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiDevice {
    /// `UIKit.UIDevice.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(main: MainThread) -> UiDevice {
        main.never()
    }

    /// `UIKit.UIDevice.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIDevice.model`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "model"))]
    pub fn model(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIDevice.localizedModel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedModel"))]
    pub fn localized_model(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIDevice.systemName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "systemName"))]
    pub fn system_name(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIDevice.systemVersion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "systemVersion"))]
    pub fn system_version(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIDevice.orientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orientation"))]
    pub fn orientation(&self) -> UiDeviceOrientation {
        match self.absent {}
    }

    /// `UIKit.UIDevice.identifierForVendor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifierForVendor"))]
    pub fn identifier_for_vendor(&self) -> Option<Uuid> {
        match self.absent {}
    }

    /// `UIKit.UIDevice.isGeneratingDeviceOrientationNotifications`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isGeneratingDeviceOrientationNotifications")
    )]
    pub fn is_generating_device_orientation_notifications(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIDevice.beginGeneratingDeviceOrientationNotifications()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "beginGeneratingDeviceOrientationNotifications()")
    )]
    pub fn begin_generating_device_orientation_notifications(&self) {
        match self.absent {}
    }
}

impl UiDevice {
    /// `UIKit.UIDevice.endGeneratingDeviceOrientationNotifications()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "endGeneratingDeviceOrientationNotifications()")
    )]
    pub fn end_generating_device_orientation_notifications(&self) {
        match self.absent {}
    }

    /// `UIKit.UIDevice.isBatteryMonitoringEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isBatteryMonitoringEnabled")
    )]
    pub fn is_battery_monitoring_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDevice.isBatteryMonitoringEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isBatteryMonitoringEnabled", set)
    )]
    pub fn set_is_battery_monitoring_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDevice.batteryState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "batteryState"))]
    pub fn battery_state(&self) -> UiDeviceBatteryState {
        match self.absent {}
    }

    /// `UIKit.UIDevice.batteryLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "batteryLevel"))]
    pub fn battery_level(&self) -> f32 {
        match self.absent {}
    }

    /// `UIKit.UIDevice.isProximityMonitoringEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isProximityMonitoringEnabled")
    )]
    pub fn is_proximity_monitoring_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDevice.isProximityMonitoringEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isProximityMonitoringEnabled", set)
    )]
    pub fn set_is_proximity_monitoring_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDevice.proximityState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "proximityState"))]
    pub fn proximity_state(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIDevice.isMultitaskingSupported`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMultitaskingSupported"))]
    pub fn is_multitasking_supported(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIDevice.userInterfaceIdiom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userInterfaceIdiom"))]
    pub fn user_interface_idiom(&self) -> UiUserInterfaceIdiom {
        match self.absent {}
    }
}

impl UiDevice {
    /// `UIKit.UIDevice.playInputClick()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "playInputClick()"))]
    pub fn play_input_click(&self) {
        match self.absent {}
    }

    /// `UIKit.UIDevice.orientationDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "orientationDidChangeNotification")
    )]
    pub fn orientation_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIDevice.batteryStateDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "batteryStateDidChangeNotification")
    )]
    pub fn battery_state_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIDevice.batteryLevelDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "batteryLevelDidChangeNotification")
    )]
    pub fn battery_level_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIDevice.proximityStateDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "proximityStateDidChangeNotification")
    )]
    pub fn proximity_state_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIDevice.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiDevice {
        main.never()
    }
}

/// `UIKit.UIDevice.BatteryState`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIDevice.BatteryState"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiDeviceBatteryState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unknown"))]
    Unknown,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unplugged"))]
    Unplugged,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "charging"))]
    Charging,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "full"))]
    Full,
}

/// `UIKit.UIDeviceOrientation`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIDeviceOrientation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiDeviceOrientation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unknown"))]
    Unknown,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "portrait"))]
    Portrait,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "portraitUpsideDown"))]
    PortraitUpsideDown,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "landscapeLeft"))]
    LandscapeLeft,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "landscapeRight"))]
    LandscapeRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "faceUp"))]
    FaceUp,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "faceDown"))]
    FaceDown,
}
