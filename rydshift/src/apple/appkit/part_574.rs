// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWorkspace {
    /// `AppKit.NSWorkspace.willUnmountNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willUnmountNotification")
    )]
    pub fn will_unmount_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.didRenameVolumeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didRenameVolumeNotification")
    )]
    pub fn did_rename_volume_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.willPowerOffNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willPowerOffNotification")
    )]
    pub fn will_power_off_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.willSleepNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willSleepNotification")
    )]
    pub fn will_sleep_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.didWakeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didWakeNotification")
    )]
    pub fn did_wake_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.screensDidSleepNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "screensDidSleepNotification")
    )]
    pub fn screens_did_sleep_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.screensDidWakeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "screensDidWakeNotification")
    )]
    pub fn screens_did_wake_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.sessionDidBecomeActiveNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sessionDidBecomeActiveNotification")
    )]
    pub fn session_did_become_active_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.sessionDidResignActiveNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sessionDidResignActiveNotification")
    )]
    pub fn session_did_resign_active_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.didChangeFileLabelsNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeFileLabelsNotification")
    )]
    pub fn did_change_file_labels_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }
}

impl NsWorkspace {
    /// `AppKit.NSWorkspace.activeSpaceDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "activeSpaceDidChangeNotification")
    )]
    pub fn active_space_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.accessibilityDisplayShouldIncreaseContrast`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityDisplayShouldIncreaseContrast")
    )]
    pub fn accessibility_display_should_increase_contrast(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.accessibilityDisplayShouldDifferentiateWithoutColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityDisplayShouldDifferentiateWithoutColor")
    )]
    pub fn accessibility_display_should_differentiate_without_color(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.accessibilityDisplayShouldReduceTransparency`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityDisplayShouldReduceTransparency")
    )]
    pub fn accessibility_display_should_reduce_transparency(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.accessibilityDisplayShouldReduceMotion`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityDisplayShouldReduceMotion")
    )]
    pub fn accessibility_display_should_reduce_motion(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.accessibilityDisplayShouldInvertColors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityDisplayShouldInvertColors")
    )]
    pub fn accessibility_display_should_invert_colors(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.isVoiceOverEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVoiceOverEnabled"))]
    pub fn is_voice_over_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.isSwitchControlEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSwitchControlEnabled"))]
    pub fn is_switch_control_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.accessibilityDisplayOptionsDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityDisplayOptionsDidChangeNotification")
    )]
    pub fn accessibility_display_options_did_change_notification(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsWorkspace {
        platform.never()
    }
}

/// `AppKit.NSWorkspace.Authorization`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSWorkspace.Authorization")
)]
pub struct NsWorkspaceAuthorization {
    pub(crate) absent: Absent,
}

impl Clone for NsWorkspaceAuthorization {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsWorkspaceAuthorization {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSWorkspace.Authorization`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsWorkspaceAuthorization> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsWorkspaceAuthorization) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsWorkspaceAuthorization {
    /// `AppKit.NSWorkspace.Authorization.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsWorkspaceAuthorization {
        platform.never()
    }
}

/// `AppKit.NSWorkspace.AuthorizationType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSWorkspace.AuthorizationType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWorkspaceAuthorizationType(pub isize);

impl NsWorkspaceAuthorizationType {
    /// `AppKit.NSWorkspace.AuthorizationType.createSymbolicLink`.
    pub const CREATE_SYMBOLIC_LINK: NsWorkspaceAuthorizationType = NsWorkspaceAuthorizationType(0);

    /// `AppKit.NSWorkspace.AuthorizationType.setAttributes`.
    pub const SET_ATTRIBUTES: NsWorkspaceAuthorizationType = NsWorkspaceAuthorizationType(1);

    /// `AppKit.NSWorkspace.AuthorizationType.replaceFile`.
    pub const REPLACE_FILE: NsWorkspaceAuthorizationType = NsWorkspaceAuthorizationType(2);
}
