// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
