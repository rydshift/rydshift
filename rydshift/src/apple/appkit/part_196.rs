// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMenu {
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
}

impl NsMenu {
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
}

/// `AppKit.NSMenuItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSMenuItem"))]
pub struct NsMenuItem {
    pub(crate) absent: Absent,
}

impl Clone for NsMenuItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMenuItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSMenuItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMenuItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMenuItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
