// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsControl {
    /// Sets `AppKit.NSControl.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font", set))]
    pub fn set_font(&self, value: Option<&NsFont>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.usesSingleLineMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesSingleLineMode"))]
    pub fn uses_single_line_mode(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSControl.usesSingleLineMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesSingleLineMode", set))]
    pub fn set_uses_single_line_mode(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode"))]
    pub fn line_break_mode(&self) -> NsLineBreakMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSControl.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode", set))]
    pub fn set_line_break_mode(&self, value: NsLineBreakMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> NsTextAlignment {
        match self.absent {}
    }

    /// Sets `AppKit.NSControl.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&self, value: NsTextAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.baseWritingDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseWritingDirection"))]
    pub fn base_writing_direction(&self) -> NsWritingDirection {
        match self.absent {}
    }

    /// Sets `AppKit.NSControl.baseWritingDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseWritingDirection", set))]
    pub fn set_base_writing_direction(&self, value: NsWritingDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.allowsExpansionToolTips`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsExpansionToolTips"))]
    pub fn allows_expansion_tool_tips(&self) -> bool {
        match self.absent {}
    }
}

impl NsControl {
    /// Sets `AppKit.NSControl.allowsExpansionToolTips`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsExpansionToolTips", set)
    )]
    pub fn set_allows_expansion_tool_tips(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.expansionFrame(withFrame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "expansionFrame(withFrame:)"))]
    pub fn expansion_frame(&self, content_frame: CgRect) -> CgRect {
        let _ = content_frame;
        match self.absent {}
    }

    /// `AppKit.NSControl.draw(withExpansionFrame:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "draw(withExpansionFrame:in:)")
    )]
    pub fn draw(&self, content_frame: CgRect, view: &NsView) {
        let _ = (content_frame, view);
        match self.absent {}
    }

    /// `AppKit.NSControl.currentEditor()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "currentEditor()"))]
    pub fn current_editor(&self) -> Option<NsText> {
        match self.absent {}
    }

    /// `AppKit.NSControl.abortEditing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "abortEditing()"))]
    pub fn abort_editing(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSControl.validateEditing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validateEditing()"))]
    pub fn validate_editing(&self) {
        match self.absent {}
    }

    /// `AppKit.NSControl.edit(withFrame:editor:delegate:event:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "edit(withFrame:editor:delegate:event:)")
    )]
    pub fn edit(
        &self,
        rect: CgRect,
        text_obj: &NsText,
        delegate: Option<&NsObject>,
        event: &NsEvent,
    ) {
        let _ = (rect, text_obj, delegate, event);
        match self.absent {}
    }

    /// `AppKit.NSControl.select(withFrame:editor:delegate:start:length:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "select(withFrame:editor:delegate:start:length:)")
    )]
    pub fn select(
        &self,
        rect: CgRect,
        text_obj: &NsText,
        delegate: Option<&NsObject>,
        sel_start: isize,
        sel_length: isize,
    ) {
        let _ = (rect, text_obj, delegate, sel_start, sel_length);
        match self.absent {}
    }

    /// `AppKit.NSControl.endEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endEditing(_:)"))]
    pub fn end_editing(&self, text_obj: &NsText) {
        let _ = text_obj;
        match self.absent {}
    }

    /// `AppKit.NSControl.cell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cell"))]
    pub fn cell(&self) -> Option<NsCell> {
        match self.absent {}
    }
}
