// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindow {
    /// `AppKit.NSWindow.beginDraggingSession(items:event:source:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "beginDraggingSession(items:event:source:)")
    )]
    pub fn begin_dragging_session(
        &self,
        items: &[&NsDraggingItem],
        event: &NsEvent,
        source: &AnyNsDraggingSource,
    ) -> NsDraggingSession {
        let _ = (items, event, source);
        match self.absent {}
    }

    /// `AppKit.NSWindow.registerForDraggedTypes(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "registerForDraggedTypes(_:)"))]
    pub fn register_for_dragged_types(&self, new_types: &[&NsPasteboardPasteboardType]) {
        let _ = new_types;
        match self.absent {}
    }

    /// `AppKit.NSWindow.unregisterDraggedTypes()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unregisterDraggedTypes()"))]
    pub fn unregister_dragged_types(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.didBecomeKeyNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didBecomeKeyNotification")
    )]
    pub fn did_become_key_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didBecomeMainNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didBecomeMainNotification")
    )]
    pub fn did_become_main_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didChangeScreenNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeScreenNotification")
    )]
    pub fn did_change_screen_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didDeminiaturizeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didDeminiaturizeNotification")
    )]
    pub fn did_deminiaturize_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didExposeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didExposeNotification")
    )]
    pub fn did_expose_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didMiniaturizeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didMiniaturizeNotification")
    )]
    pub fn did_miniaturize_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didMoveNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didMoveNotification")
    )]
    pub fn did_move_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.didResignKeyNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didResignKeyNotification")
    )]
    pub fn did_resign_key_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didResignMainNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didResignMainNotification")
    )]
    pub fn did_resign_main_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didResizeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didResizeNotification")
    )]
    pub fn did_resize_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didUpdateNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didUpdateNotification")
    )]
    pub fn did_update_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.willCloseNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willCloseNotification")
    )]
    pub fn will_close_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.willMiniaturizeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willMiniaturizeNotification")
    )]
    pub fn will_miniaturize_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.willMoveNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willMoveNotification")
    )]
    pub fn will_move_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.willBeginSheetNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willBeginSheetNotification")
    )]
    pub fn will_begin_sheet_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didEndSheetNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didEndSheetNotification")
    )]
    pub fn did_end_sheet_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didChangeBackingPropertiesNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeBackingPropertiesNotification")
    )]
    pub fn did_change_backing_properties_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.oldScaleFactorUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "oldScaleFactorUserInfoKey")
    )]
    pub fn old_scale_factor_user_info_key(main: MainThread) -> String {
        main.never()
    }

    /// `AppKit.NSWindow.oldColorSpaceUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "oldColorSpaceUserInfoKey")
    )]
    pub fn old_color_space_user_info_key(main: MainThread) -> String {
        main.never()
    }

    /// `AppKit.NSWindow.didChangeScreenProfileNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeScreenProfileNotification")
    )]
    pub fn did_change_screen_profile_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.willStartLiveResizeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willStartLiveResizeNotification")
    )]
    pub fn will_start_live_resize_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didEndLiveResizeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didEndLiveResizeNotification")
    )]
    pub fn did_end_live_resize_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.willEnterFullScreenNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willEnterFullScreenNotification")
    )]
    pub fn will_enter_full_screen_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didEnterFullScreenNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didEnterFullScreenNotification")
    )]
    pub fn did_enter_full_screen_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.willExitFullScreenNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willExitFullScreenNotification")
    )]
    pub fn will_exit_full_screen_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didExitFullScreenNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didExitFullScreenNotification")
    )]
    pub fn did_exit_full_screen_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.willEnterVersionBrowserNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willEnterVersionBrowserNotification")
    )]
    pub fn will_enter_version_browser_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }
}
