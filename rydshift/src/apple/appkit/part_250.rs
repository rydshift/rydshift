// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMenu {
    /// `AppKit.NSMenu.minimumWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumWidth"))]
    pub fn minimum_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenu.minimumWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumWidth", set))]
    pub fn set_minimum_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenu.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size"))]
    pub fn size(&self) -> CgSize {
        match self.absent {}
    }

    /// `AppKit.NSMenu.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font"))]
    pub fn font(&self) -> Option<NsFont> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenu.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font", set))]
    pub fn set_font(&self, value: Option<&NsFont>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenu.allowsContextMenuPlugIns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsContextMenuPlugIns"))]
    pub fn allows_context_menu_plug_ins(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenu.allowsContextMenuPlugIns`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsContextMenuPlugIns", set)
    )]
    pub fn set_allows_context_menu_plug_ins(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenu.automaticallyInsertsWritingToolsItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "automaticallyInsertsWritingToolsItems",
            available = "macOS 15.2"
        )
    )]
    pub fn automatically_inserts_writing_tools_items(&self, since: SinceMacos15_2) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `AppKit.NSMenu.automaticallyInsertsWritingToolsItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "automaticallyInsertsWritingToolsItems",
            set,
            available = "macOS 15.2"
        )
    )]
    pub fn set_automatically_inserts_writing_tools_items(
        &self,
        since: SinceMacos15_2,
        value: bool,
    ) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `AppKit.NSMenu.showsStateColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsStateColumn"))]
    pub fn shows_state_column(&self) -> bool {
        match self.absent {}
    }
}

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
