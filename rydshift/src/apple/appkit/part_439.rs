// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsText {
    /// Sets `AppKit.NSText.baseWritingDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseWritingDirection", set))]
    pub fn set_base_writing_direction(&self, value: NsWritingDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.setTextColor(_:range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setTextColor(_:range:)"))]
    pub fn set_text_color_range(&self, color: Option<&NsColor>, range: NsRange) {
        let _ = (color, range);
        match self.absent {}
    }

    /// `AppKit.NSText.setFont(_:range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setFont(_:range:)"))]
    pub fn set_font_range(&self, font: &NsFont, range: NsRange) {
        let _ = (font, range);
        match self.absent {}
    }

    /// `AppKit.NSText.maxSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxSize"))]
    pub fn max_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSText.maxSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxSize", set))]
    pub fn set_max_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.minSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minSize"))]
    pub fn min_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSText.minSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minSize", set))]
    pub fn set_min_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.isHorizontallyResizable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHorizontallyResizable"))]
    pub fn is_horizontally_resizable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSText.isHorizontallyResizable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isHorizontallyResizable", set)
    )]
    pub fn set_is_horizontally_resizable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.isVerticallyResizable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVerticallyResizable"))]
    pub fn is_vertically_resizable(&self) -> bool {
        match self.absent {}
    }
}

impl NsText {
    /// Sets `AppKit.NSText.isVerticallyResizable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isVerticallyResizable", set)
    )]
    pub fn set_is_vertically_resizable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.sizeToFit()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sizeToFit()"))]
    pub fn size_to_fit(&self) {
        match self.absent {}
    }

    /// `AppKit.NSText.copy(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "copy(_:)"))]
    pub fn copy(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.copyFont(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "copyFont(_:)"))]
    pub fn copy_font(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.copyRuler(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "copyRuler(_:)"))]
    pub fn copy_ruler(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.cut(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cut(_:)"))]
    pub fn cut(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.delete(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "delete(_:)"))]
    pub fn delete(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.paste(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "paste(_:)"))]
    pub fn paste(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.pasteFont(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pasteFont(_:)"))]
    pub fn paste_font(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.pasteRuler(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pasteRuler(_:)"))]
    pub fn paste_ruler(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

impl NsText {
    /// `AppKit.NSText.selectAll(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectAll(_:)"))]
    pub fn select_all(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.changeFont(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "changeFont(_:)"))]
    pub fn change_font(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.alignLeft(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "alignLeft(_:)"))]
    pub fn align_left(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.alignRight(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "alignRight(_:)"))]
    pub fn align_right(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.alignCenter(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "alignCenter(_:)"))]
    pub fn align_center(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "subscript(_:)"))]
    pub fn subscript(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.superscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "superscript(_:)"))]
    pub fn superscript(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.underline(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "underline(_:)"))]
    pub fn underline(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.unscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unscript(_:)"))]
    pub fn unscript(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSText.showGuessPanel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "showGuessPanel(_:)"))]
    pub fn show_guess_panel(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}
