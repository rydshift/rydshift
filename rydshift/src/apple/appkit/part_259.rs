// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMenuItem {
    /// `AppKit.NSMenuItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMenuItem {
        platform.never()
    }

    /// `AppKit.NSMenuItem.accessibilityLayoutPoint(forScreenPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityLayoutPoint(forScreenPoint:)")
    )]
    pub fn accessibility_layout_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityLayoutSize(forScreenSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityLayoutSize(forScreenSize:)")
    )]
    pub fn accessibility_layout_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityScreenPoint(forLayoutPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityScreenPoint(forLayoutPoint:)")
    )]
    pub fn accessibility_screen_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityScreenSize(forLayoutSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityScreenSize(forLayoutSize:)")
    )]
    pub fn accessibility_screen_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityAttributedString(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityAttributedString(for:)")
    )]
    pub fn accessibility_attributed_string(&self, range: NsRange) -> Option<NsAttributedString> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityRange(forLine:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityRange(forLine:)")
    )]
    pub fn accessibility_range_for_line(&self, line: isize) -> NsRange {
        let _ = line;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityString(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityString(for:)"))]
    pub fn accessibility_string(&self, range: NsRange) -> Option<String> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityRange(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityRange(for:)"))]
    pub fn accessibility_range_for(&self, point: CgPoint) -> NsRange {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityFrame(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityFrame(for:)"))]
    pub fn accessibility_frame_for(&self, range: NsRange) -> CgRect {
        let _ = range;
        match self.absent {}
    }
}

impl NsMenuItem {
    /// `AppKit.NSMenuItem.accessibilityRTF(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityRTF(for:)"))]
    pub fn accessibility_rtf(&self, range: NsRange) -> Option<Vec<u8>> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityStyleRange(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityStyleRange(for:)")
    )]
    pub fn accessibility_style_range(&self, index: isize) -> NsRange {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityLine(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLine(for:)"))]
    pub fn accessibility_line(&self, index: isize) -> isize {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityPerformCancel()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformCancel()")
    )]
    pub fn accessibility_perform_cancel(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityPerformConfirm()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformConfirm()")
    )]
    pub fn accessibility_perform_confirm(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityPerformDecrement()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformDecrement()")
    )]
    pub fn accessibility_perform_decrement(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityPerformDelete()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformDelete()")
    )]
    pub fn accessibility_perform_delete(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityPerformIncrement()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformIncrement()")
    )]
    pub fn accessibility_perform_increment(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityPerformPick()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityPerformPick()"))]
    pub fn accessibility_perform_pick(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityPerformPress()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityPerformPress()"))]
    pub fn accessibility_perform_press(&self) -> bool {
        match self.absent {}
    }
}

impl NsMenuItem {
    /// `AppKit.NSMenuItem.accessibilityPerformRaise()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityPerformRaise()"))]
    pub fn accessibility_perform_raise(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityPerformShowAlternateUI()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformShowAlternateUI()")
    )]
    pub fn accessibility_perform_show_alternate_ui(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityPerformShowDefaultUI()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformShowDefaultUI()")
    )]
    pub fn accessibility_perform_show_default_ui(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityPerformShowMenu()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformShowMenu()")
    )]
    pub fn accessibility_perform_show_menu(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.isAccessibilityElement()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityElement()"))]
    pub fn is_accessibility_element(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityElement(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityElement(_:)"))]
    pub fn set_accessibility_element(&self, accessibility_element: bool) {
        let _ = accessibility_element;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityFrame()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityFrame()"))]
    pub fn accessibility_frame(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityFrame(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityFrame(_:)"))]
    pub fn set_accessibility_frame(&self, accessibility_frame: CgRect) {
        let _ = accessibility_frame;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.isAccessibilityFocused()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityFocused()"))]
    pub fn is_accessibility_focused(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityFocused(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityFocused(_:)"))]
    pub fn set_accessibility_focused(&self, accessibility_focused: bool) {
        let _ = accessibility_focused;
        match self.absent {}
    }
}
