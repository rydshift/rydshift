// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsApplication {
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

    /// `AppKit.NSApplication.displayWindowRunLoopOrdering`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "displayWindowRunLoopOrdering")
    )]
    pub fn display_window_run_loop_ordering(main: MainThread) -> isize {
        main.never()
    }

    /// `AppKit.NSApplication.resetCursorRectsRunLoopOrdering`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "resetCursorRectsRunLoopOrdering")
    )]
    pub fn reset_cursor_rects_run_loop_ordering(main: MainThread) -> isize {
        main.never()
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

impl NsApplication {
    /// `AppKit.NSApplication.accessibilityScreenPoint(forLayoutPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityScreenPoint(forLayoutPoint:)")
    )]
    pub fn accessibility_screen_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityScreenSize(forLayoutSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityScreenSize(forLayoutSize:)")
    )]
    pub fn accessibility_screen_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityAttributedString(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityAttributedString(for:)")
    )]
    pub fn accessibility_attributed_string(&self, range: NsRange) -> Option<NsAttributedString> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityRange(forLine:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityRange(forLine:)")
    )]
    pub fn accessibility_range_for_line(&self, line: isize) -> NsRange {
        let _ = line;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityString(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityString(for:)"))]
    pub fn accessibility_string(&self, range: NsRange) -> Option<String> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityRange(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityRange(for:)"))]
    pub fn accessibility_range_for(&self, point: CgPoint) -> NsRange {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityFrame(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityFrame(for:)"))]
    pub fn accessibility_frame_for(&self, range: NsRange) -> CgRect {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityRTF(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityRTF(for:)"))]
    pub fn accessibility_rtf(&self, range: NsRange) -> Option<Vec<u8>> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityStyleRange(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityStyleRange(for:)")
    )]
    pub fn accessibility_style_range(&self, index: isize) -> NsRange {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityLine(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLine(for:)"))]
    pub fn accessibility_line(&self, index: isize) -> isize {
        let _ = index;
        match self.absent {}
    }
}
