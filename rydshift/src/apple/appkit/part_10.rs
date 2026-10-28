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
    rydshift_tool::apple(cases = "AppKit.NSAccessibilityOrientation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsAccessibilityOrientation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unknown"))]
    Unknown,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "vertical"))]
    Vertical,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "horizontal"))]
    Horizontal,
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

impl NsAccessibilityParameterizedAttribute {
    /// `AppKit.NSAccessibility.ParameterizedAttribute.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAccessibilityParameterizedAttribute {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.lineForIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lineForIndex"))]
    pub fn line_for_index(platform: Platform) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.rangeForLine`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rangeForLine"))]
    pub fn range_for_line(platform: Platform) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.stringForRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "stringForRange"))]
    pub fn string_for_range(platform: Platform) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.rangeForPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rangeForPosition"))]
    pub fn range_for_position(platform: Platform) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.rangeForIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rangeForIndex"))]
    pub fn range_for_index(platform: Platform) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.boundsForRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "boundsForRange"))]
    pub fn bounds_for_range(platform: Platform) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.rtfForRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rtfForRange"))]
    pub fn rtf_for_range(platform: Platform) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.styleRangeForIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "styleRangeForIndex"))]
    pub fn style_range_for_index(platform: Platform) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.attributedStringForRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "attributedStringForRange")
    )]
    pub fn attributed_string_for_range(
        platform: Platform,
    ) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }
}
