// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsApplication {
    /// `AppKit.NSApplication.didChangeOcclusionStateNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeOcclusionStateNotification")
    )]
    pub fn did_change_occlusion_state_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSApplication.updateWindowsRunLoopOrdering`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "updateWindowsRunLoopOrdering")
    )]
    pub fn update_windows_run_loop_ordering(main: MainThread) -> isize {
        main.never()
    }

    /// `AppKit.NSApplication.orderFrontColorPanel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "orderFrontColorPanel(_:)"))]
    pub fn order_front_color_panel(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.isAutomaticCustomizeTouchBarMenuItemEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticCustomizeTouchBarMenuItemEnabled")
    )]
    pub fn is_automatic_customize_touch_bar_menu_item_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSApplication.isAutomaticCustomizeTouchBarMenuItemEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticCustomizeTouchBarMenuItemEnabled", set)
    )]
    pub fn set_is_automatic_customize_touch_bar_menu_item_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSApplication.toggleTouchBarCustomizationPalette(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "toggleTouchBarCustomizationPalette(_:)")
    )]
    pub fn toggle_touch_bar_customization_palette(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.extendStateRestoration()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "extendStateRestoration()"))]
    pub fn extend_state_restoration(&self) {
        match self.absent {}
    }

    /// `AppKit.NSApplication.completeStateRestoration()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "completeStateRestoration()"))]
    pub fn complete_state_restoration(&self) {
        match self.absent {}
    }

    /// `AppKit.NSApplication.didFinishRestoringWindowsNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didFinishRestoringWindowsNotification")
    )]
    pub fn did_finish_restoring_windows_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSApplication.displayWindowRunLoopOrdering`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "displayWindowRunLoopOrdering")
    )]
    pub fn display_window_run_loop_ordering(main: MainThread) -> isize {
        main.never()
    }
}

impl NsApplication {
    /// `AppKit.NSApplication.resetCursorRectsRunLoopOrdering`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "resetCursorRectsRunLoopOrdering")
    )]
    pub fn reset_cursor_rects_run_loop_ordering(main: MainThread) -> isize {
        main.never()
    }

    /// `AppKit.NSApplication.runPageLayout(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "runPageLayout(_:)"))]
    pub fn run_page_layout(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.registerUserInterfaceItemSearchHandler(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "registerUserInterfaceItemSearchHandler(_:)")
    )]
    pub fn register_user_interface_item_search_handler(
        &self,
        handler: &AnyNsUserInterfaceItemSearching,
    ) {
        let _ = handler;
        match self.absent {}
    }

    /// `AppKit.NSApplication.unregisterUserInterfaceItemSearchHandler(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "unregisterUserInterfaceItemSearchHandler(_:)")
    )]
    pub fn unregister_user_interface_item_search_handler(
        &self,
        handler: &AnyNsUserInterfaceItemSearching,
    ) {
        let _ = handler;
        match self.absent {}
    }

    /// `AppKit.NSApplication.activateContextHelpMode(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "activateContextHelpMode(_:)"))]
    pub fn activate_context_help_mode(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.showHelp(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "showHelp(_:)"))]
    pub fn show_help(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsApplication {
        main.never()
    }

    /// `AppKit.NSApplication.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsApplication> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSApplication.accessibilityLayoutPoint(forScreenPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityLayoutPoint(forScreenPoint:)")
    )]
    pub fn accessibility_layout_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityLayoutSize(forScreenSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityLayoutSize(forScreenSize:)")
    )]
    pub fn accessibility_layout_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }
}
