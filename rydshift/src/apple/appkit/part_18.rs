// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilityNotification {
    /// `AppKit.NSAccessibility.Notification.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsAccessibilityNotification {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.mainWindowChanged`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "mainWindowChanged"))]
    pub fn main_window_changed(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.focusedWindowChanged`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "focusedWindowChanged")
    )]
    pub fn focused_window_changed(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.focusedUIElementChanged`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "focusedUIElementChanged")
    )]
    pub fn focused_ui_element_changed(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.applicationActivated`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "applicationActivated")
    )]
    pub fn application_activated(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.applicationDeactivated`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "applicationDeactivated")
    )]
    pub fn application_deactivated(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.applicationHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "applicationHidden"))]
    pub fn application_hidden(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.applicationShown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "applicationShown"))]
    pub fn application_shown(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.windowCreated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "windowCreated"))]
    pub fn window_created(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.windowMoved`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "windowMoved"))]
    pub fn window_moved(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }
}

impl NsAccessibilityNotification {
    /// `AppKit.NSAccessibility.Notification.windowResized`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "windowResized"))]
    pub fn window_resized(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.windowMiniaturized`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "windowMiniaturized"))]
    pub fn window_miniaturized(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.windowDeminiaturized`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "windowDeminiaturized")
    )]
    pub fn window_deminiaturized(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.drawerCreated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "drawerCreated"))]
    pub fn drawer_created(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.sheetCreated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sheetCreated"))]
    pub fn sheet_created(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.uiElementDestroyed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "uiElementDestroyed"))]
    pub fn ui_element_destroyed(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.valueChanged`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "valueChanged"))]
    pub fn value_changed(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.titleChanged`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "titleChanged"))]
    pub fn title_changed(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.resized`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "resized"))]
    pub fn resized(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.moved`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "moved"))]
    pub fn moved(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }
}

impl NsAccessibilityNotification {
    /// `AppKit.NSAccessibility.Notification.created`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "created"))]
    pub fn created(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.layoutChanged`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "layoutChanged"))]
    pub fn layout_changed(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.helpTagCreated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "helpTagCreated"))]
    pub fn help_tag_created(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.selectedTextChanged`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectedTextChanged")
    )]
    pub fn selected_text_changed(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.rowCountChanged`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rowCountChanged"))]
    pub fn row_count_changed(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.selectedChildrenChanged`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectedChildrenChanged")
    )]
    pub fn selected_children_changed(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.selectedRowsChanged`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectedRowsChanged")
    )]
    pub fn selected_rows_changed(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.selectedColumnsChanged`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectedColumnsChanged")
    )]
    pub fn selected_columns_changed(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.rowExpanded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rowExpanded"))]
    pub fn row_expanded(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.rowCollapsed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rowCollapsed"))]
    pub fn row_collapsed(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }
}
