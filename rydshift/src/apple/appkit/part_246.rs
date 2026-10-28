// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMenu {
    /// Sets `AppKit.NSMenu.showsStateColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsStateColumn", set))]
    pub fn set_shows_state_column(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenu.userInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "userInterfaceLayoutDirection")
    )]
    pub fn user_interface_layout_direction(&self) -> NsUserInterfaceLayoutDirection {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenu.userInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "userInterfaceLayoutDirection", set)
    )]
    pub fn set_user_interface_layout_direction(&self, value: NsUserInterfaceLayoutDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenu.presentationStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentationStyle"))]
    pub fn presentation_style(&self) -> NsMenuPresentationStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenu.presentationStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentationStyle", set))]
    pub fn set_presentation_style(&self, value: NsMenuPresentationStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenu.selectionMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionMode"))]
    pub fn selection_mode(&self) -> NsMenuSelectionMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenu.selectionMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionMode", set))]
    pub fn set_selection_mode(&self, value: NsMenuSelectionMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenu.selectedItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedItems"))]
    pub fn selected_items(&self) -> Vec<NsMenuItem> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenu.selectedItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedItems", set))]
    pub fn set_selected_items(&self, value: &[&NsMenuItem]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenu.submenuAction(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "submenuAction(_:)"))]
    pub fn submenu_action(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

impl NsMenu {
    /// `AppKit.NSMenu.propertiesToUpdate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "propertiesToUpdate"))]
    pub fn properties_to_update(&self) -> NsMenuProperties {
        match self.absent {}
    }

    /// `AppKit.NSMenu.willSendActionNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willSendActionNotification")
    )]
    pub fn will_send_action_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSMenu.didSendActionNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didSendActionNotification")
    )]
    pub fn did_send_action_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSMenu.didAddItemNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didAddItemNotification")
    )]
    pub fn did_add_item_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSMenu.didRemoveItemNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didRemoveItemNotification")
    )]
    pub fn did_remove_item_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSMenu.didChangeItemNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeItemNotification")
    )]
    pub fn did_change_item_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSMenu.didBeginTrackingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didBeginTrackingNotification")
    )]
    pub fn did_begin_tracking_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSMenu.didEndTrackingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didEndTrackingNotification")
    )]
    pub fn did_end_tracking_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSMenu.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMenu {
        platform.never()
    }

    /// `AppKit.NSMenu.accessibilityLayoutPoint(forScreenPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityLayoutPoint(forScreenPoint:)")
    )]
    pub fn accessibility_layout_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }
}

impl NsMenu {
    /// `AppKit.NSMenu.accessibilityLayoutSize(forScreenSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityLayoutSize(forScreenSize:)")
    )]
    pub fn accessibility_layout_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSMenu.accessibilityScreenPoint(forLayoutPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityScreenPoint(forLayoutPoint:)")
    )]
    pub fn accessibility_screen_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSMenu.accessibilityScreenSize(forLayoutSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityScreenSize(forLayoutSize:)")
    )]
    pub fn accessibility_screen_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSMenu.accessibilityAttributedString(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityAttributedString(for:)")
    )]
    pub fn accessibility_attributed_string(&self, range: NsRange) -> Option<NsAttributedString> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSMenu.accessibilityRange(forLine:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityRange(forLine:)")
    )]
    pub fn accessibility_range_for_line(&self, line: isize) -> NsRange {
        let _ = line;
        match self.absent {}
    }

    /// `AppKit.NSMenu.accessibilityString(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityString(for:)"))]
    pub fn accessibility_string(&self, range: NsRange) -> Option<String> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSMenu.accessibilityRange(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityRange(for:)"))]
    pub fn accessibility_range_for(&self, point: CgPoint) -> NsRange {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSMenu.accessibilityFrame(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityFrame(for:)"))]
    pub fn accessibility_frame_for(&self, range: NsRange) -> CgRect {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSMenu.accessibilityRTF(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityRTF(for:)"))]
    pub fn accessibility_rtf(&self, range: NsRange) -> Option<Vec<u8>> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSMenu.accessibilityStyleRange(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityStyleRange(for:)")
    )]
    pub fn accessibility_style_range(&self, index: isize) -> NsRange {
        let _ = index;
        match self.absent {}
    }
}
