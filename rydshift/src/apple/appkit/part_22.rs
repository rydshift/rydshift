// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilityNotification {
    /// `AppKit.NSAccessibility.Notification.unitsChanged`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unitsChanged"))]
    pub fn units_changed(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.selectedChildrenMoved`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectedChildrenMoved")
    )]
    pub fn selected_children_moved(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.announcementRequested`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "announcementRequested")
    )]
    pub fn announcement_requested(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }
}

/// `AppKit.NSAccessibility.NotificationUserInfoKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSAccessibility.NotificationUserInfoKey")
)]
pub struct NsAccessibilityNotificationUserInfoKey {
    pub(crate) absent: Absent,
}

impl Clone for NsAccessibilityNotificationUserInfoKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAccessibilityNotificationUserInfoKey {
    /// `AppKit.NSAccessibility.NotificationUserInfoKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAccessibilityNotificationUserInfoKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAccessibility.NotificationUserInfoKey.uiElements`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "uiElements"))]
    pub fn ui_elements(platform: Platform) -> NsAccessibilityNotificationUserInfoKey {
        platform.never()
    }

    /// `AppKit.NSAccessibility.NotificationUserInfoKey.priority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "priority"))]
    pub fn priority(platform: Platform) -> NsAccessibilityNotificationUserInfoKey {
        platform.never()
    }

    /// `AppKit.NSAccessibility.NotificationUserInfoKey.announcement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "announcement"))]
    pub fn announcement(platform: Platform) -> NsAccessibilityNotificationUserInfoKey {
        platform.never()
    }
}

/// `AppKit.NSAccessibilityOrientation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSAccessibilityOrientation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsAccessibilityOrientation(pub isize);

impl NsAccessibilityOrientation {
    /// `AppKit.NSAccessibilityOrientation.unknown`.
    pub const UNKNOWN: NsAccessibilityOrientation = NsAccessibilityOrientation(0);

    /// `AppKit.NSAccessibilityOrientation.vertical`.
    pub const VERTICAL: NsAccessibilityOrientation = NsAccessibilityOrientation(1);

    /// `AppKit.NSAccessibilityOrientation.horizontal`.
    pub const HORIZONTAL: NsAccessibilityOrientation = NsAccessibilityOrientation(2);
}

/// `AppKit.NSAccessibility.OrientationValue`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSAccessibility.OrientationValue")
)]
pub struct NsAccessibilityOrientationValue {
    pub(crate) absent: Absent,
}

impl Clone for NsAccessibilityOrientationValue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAccessibilityOrientationValue {
    /// `AppKit.NSAccessibility.OrientationValue.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsAccessibilityOrientationValue {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAccessibility.OrientationValue.vertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "vertical"))]
    pub fn vertical(platform: Platform) -> NsAccessibilityOrientationValue {
        platform.never()
    }

    /// `AppKit.NSAccessibility.OrientationValue.horizontal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "horizontal"))]
    pub fn horizontal(platform: Platform) -> NsAccessibilityOrientationValue {
        platform.never()
    }

    /// `AppKit.NSAccessibility.OrientationValue.unknown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unknown"))]
    pub fn unknown(platform: Platform) -> NsAccessibilityOrientationValue {
        platform.never()
    }
}

/// `any AppKit.NSAccessibilityOutline`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSAccessibilityOutline")
)]
pub struct AnyNsAccessibilityOutline {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsAccessibilityOutline {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsAccessibilityOutline {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsAccessibilityOutline) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSAccessibility.ParameterizedAttribute`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSAccessibility.ParameterizedAttribute")
)]
pub struct NsAccessibilityParameterizedAttribute {
    pub(crate) absent: Absent,
}

impl Clone for NsAccessibilityParameterizedAttribute {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
