// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilityNotification {
    /// `AppKit.NSAccessibility.Notification.NSAccessibilityAutocorrectionOccurred`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSAccessibilityAutocorrectionOccurred",
            available = "macOS 26.0"
        )
    )]
    pub fn ns_accessibility_autocorrection_occurred(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilityNotification {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.NSAccessibilityTextInputMarkingSessionBegan`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSAccessibilityTextInputMarkingSessionBegan")
    )]
    pub fn ns_accessibility_text_input_marking_session_began(
        platform: Platform,
    ) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.NSAccessibilityTextInputMarkingSessionEnded`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSAccessibilityTextInputMarkingSessionEnded")
    )]
    pub fn ns_accessibility_text_input_marking_session_ended(
        platform: Platform,
    ) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.NSAccessibilityDraggingSourceDragBegan`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSAccessibilityDraggingSourceDragBegan")
    )]
    pub fn ns_accessibility_dragging_source_drag_began(
        platform: Platform,
    ) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.NSAccessibilityDraggingSourceDragEnded`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSAccessibilityDraggingSourceDragEnded")
    )]
    pub fn ns_accessibility_dragging_source_drag_ended(
        platform: Platform,
    ) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.NSAccessibilityDraggingDestinationDropAllowed`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSAccessibilityDraggingDestinationDropAllowed")
    )]
    pub fn ns_accessibility_dragging_destination_drop_allowed(
        platform: Platform,
    ) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.NSAccessibilityDraggingDestinationDropNotAllowed`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSAccessibilityDraggingDestinationDropNotAllowed")
    )]
    pub fn ns_accessibility_dragging_destination_drop_not_allowed(
        platform: Platform,
    ) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.NSAccessibilityDraggingDestinationDragAccepted`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSAccessibilityDraggingDestinationDragAccepted")
    )]
    pub fn ns_accessibility_dragging_destination_drag_accepted(
        platform: Platform,
    ) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.NSAccessibilityDraggingDestinationDragNotAccepted`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSAccessibilityDraggingDestinationDragNotAccepted"
        )
    )]
    pub fn ns_accessibility_dragging_destination_drag_not_accepted(
        platform: Platform,
    ) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.selectedCellsChanged`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectedCellsChanged")
    )]
    pub fn selected_cells_changed(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }
}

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
