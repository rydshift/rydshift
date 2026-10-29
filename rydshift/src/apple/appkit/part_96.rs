// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCell {
    /// `AppKit.NSCell.draw(withExpansionFrame:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "draw(withExpansionFrame:in:)")
    )]
    pub fn draw_with_expansion_frame_in(&self, cell_frame: CgRect, view: &NsView) {
        let _ = (cell_frame, view);
        match self.absent {}
    }

    /// `AppKit.NSCell.backgroundStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundStyle"))]
    pub fn background_style(&self) -> NsViewBackgroundStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.backgroundStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundStyle", set))]
    pub fn set_background_style(&self, value: NsViewBackgroundStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.interiorBackgroundStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interiorBackgroundStyle"))]
    pub fn interior_background_style(&self) -> NsViewBackgroundStyle {
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityLayoutPoint(forScreenPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityLayoutPoint(forScreenPoint:)")
    )]
    pub fn accessibility_layout_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityLayoutSize(forScreenSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityLayoutSize(forScreenSize:)")
    )]
    pub fn accessibility_layout_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityScreenPoint(forLayoutPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityScreenPoint(forLayoutPoint:)")
    )]
    pub fn accessibility_screen_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityScreenSize(forLayoutSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityScreenSize(forLayoutSize:)")
    )]
    pub fn accessibility_screen_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityAttributedString(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityAttributedString(for:)")
    )]
    pub fn accessibility_attributed_string(&self, range: NsRange) -> Option<NsAttributedString> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityRange(forLine:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityRange(forLine:)")
    )]
    pub fn accessibility_range_for_line(&self, line: isize) -> NsRange {
        let _ = line;
        match self.absent {}
    }
}

impl NsCell {
    /// `AppKit.NSCell.accessibilityString(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityString(for:)"))]
    pub fn accessibility_string(&self, range: NsRange) -> Option<String> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityRange(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityRange(for:)"))]
    pub fn accessibility_range_for(&self, point: CgPoint) -> NsRange {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityFrame(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityFrame(for:)"))]
    pub fn accessibility_frame_for(&self, range: NsRange) -> CgRect {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityRTF(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityRTF(for:)"))]
    pub fn accessibility_rtf(&self, range: NsRange) -> Option<Vec<u8>> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityStyleRange(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityStyleRange(for:)")
    )]
    pub fn accessibility_style_range(&self, index: isize) -> NsRange {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityLine(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLine(for:)"))]
    pub fn accessibility_line(&self, index: isize) -> isize {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityPerformCancel()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformCancel()")
    )]
    pub fn accessibility_perform_cancel(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityPerformConfirm()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformConfirm()")
    )]
    pub fn accessibility_perform_confirm(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityPerformDecrement()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformDecrement()")
    )]
    pub fn accessibility_perform_decrement(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityPerformDelete()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformDelete()")
    )]
    pub fn accessibility_perform_delete(&self) -> bool {
        match self.absent {}
    }
}

impl NsCell {
    /// `AppKit.NSCell.accessibilityPerformIncrement()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformIncrement()")
    )]
    pub fn accessibility_perform_increment(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityPerformPick()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityPerformPick()"))]
    pub fn accessibility_perform_pick(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityPerformPress()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityPerformPress()"))]
    pub fn accessibility_perform_press(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityPerformRaise()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityPerformRaise()"))]
    pub fn accessibility_perform_raise(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityPerformShowAlternateUI()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformShowAlternateUI()")
    )]
    pub fn accessibility_perform_show_alternate_ui(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityPerformShowDefaultUI()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformShowDefaultUI()")
    )]
    pub fn accessibility_perform_show_default_ui(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityPerformShowMenu()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformShowMenu()")
    )]
    pub fn accessibility_perform_show_menu(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.isAccessibilityElement()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityElement()"))]
    pub fn is_accessibility_element(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityElement(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityElement(_:)"))]
    pub fn set_accessibility_element(&self, accessibility_element: bool) {
        let _ = accessibility_element;
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityFrame()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityFrame()"))]
    pub fn accessibility_frame(&self) -> CgRect {
        match self.absent {}
    }
}
