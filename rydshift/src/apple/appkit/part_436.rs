// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsText {
    /// `AppKit.NSText.readRTFD(fromFile:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "readRTFD(fromFile:)"))]
    pub fn read_rtfd(&self, path: &str) -> bool {
        let _ = path;
        match self.absent {}
    }

    /// `AppKit.NSText.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsTextDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSText.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsTextDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable"))]
    pub fn is_editable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSText.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable", set))]
    pub fn set_is_editable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.isSelectable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelectable"))]
    pub fn is_selectable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSText.isSelectable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelectable", set))]
    pub fn set_is_selectable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.isRichText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRichText"))]
    pub fn is_rich_text(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSText.isRichText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRichText", set))]
    pub fn set_is_rich_text(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.importsGraphics`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "importsGraphics"))]
    pub fn imports_graphics(&self) -> bool {
        match self.absent {}
    }
}

impl NsText {
    /// Sets `AppKit.NSText.importsGraphics`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "importsGraphics", set))]
    pub fn set_imports_graphics(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.isFieldEditor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFieldEditor"))]
    pub fn is_field_editor(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSText.isFieldEditor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFieldEditor", set))]
    pub fn set_is_field_editor(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.usesFontPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFontPanel"))]
    pub fn uses_font_panel(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSText.usesFontPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFontPanel", set))]
    pub fn set_uses_font_panel(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground"))]
    pub fn draws_background(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSText.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground", set))]
    pub fn set_draws_background(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSText.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.isRulerVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRulerVisible"))]
    pub fn is_ruler_visible(&self) -> bool {
        match self.absent {}
    }
}

impl NsText {
    /// `AppKit.NSText.selectedRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedRange"))]
    pub fn selected_range(&self) -> NsRange {
        match self.absent {}
    }

    /// Sets `AppKit.NSText.selectedRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedRange", set))]
    pub fn set_selected_range(&self, value: NsRange) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.scrollRangeToVisible(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollRangeToVisible(_:)"))]
    pub fn scroll_range_to_visible(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSText.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font"))]
    pub fn font(&self) -> Option<NsFont> {
        match self.absent {}
    }

    /// Sets `AppKit.NSText.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font", set))]
    pub fn set_font(&self, value: Option<&NsFont>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor"))]
    pub fn text_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSText.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor", set))]
    pub fn set_text_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> NsTextAlignment {
        match self.absent {}
    }

    /// Sets `AppKit.NSText.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&self, value: NsTextAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.baseWritingDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseWritingDirection"))]
    pub fn base_writing_direction(&self) -> NsWritingDirection {
        match self.absent {}
    }
}
