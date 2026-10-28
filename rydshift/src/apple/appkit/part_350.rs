// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextView {
    /// Sets `AppKit.NSTextView.allowsUndo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsUndo", set))]
    pub fn set_allows_undo(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.breakUndoCoalescing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "breakUndoCoalescing()"))]
    pub fn break_undo_coalescing(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextView.isCoalescingUndo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isCoalescingUndo"))]
    pub fn is_coalescing_undo(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTextView.allowsImageEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsImageEditing"))]
    pub fn allows_image_editing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.allowsImageEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsImageEditing", set))]
    pub fn set_allows_image_editing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.showFindIndicator(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "showFindIndicator(for:)"))]
    pub fn show_find_indicator(&self, char_range: NsRange) {
        let _ = char_range;
        match self.absent {}
    }

    /// `AppKit.NSTextView.usesRolloverButtonForSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesRolloverButtonForSelection")
    )]
    pub fn uses_rollover_button_for_selection(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.usesRolloverButtonForSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesRolloverButtonForSelection", set)
    )]
    pub fn set_uses_rollover_button_for_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable"))]
    pub fn is_editable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable", set))]
    pub fn set_is_editable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsTextView {
    /// `AppKit.NSTextView.isSelectable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelectable"))]
    pub fn is_selectable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.isSelectable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelectable", set))]
    pub fn set_is_selectable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.isRichText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRichText"))]
    pub fn is_rich_text(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.isRichText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRichText", set))]
    pub fn set_is_rich_text(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.importsGraphics`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "importsGraphics"))]
    pub fn imports_graphics(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.importsGraphics`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "importsGraphics", set))]
    pub fn set_imports_graphics(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground"))]
    pub fn draws_background(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground", set))]
    pub fn set_draws_background(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }
}

impl NsTextView {
    /// `AppKit.NSTextView.isFieldEditor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFieldEditor"))]
    pub fn is_field_editor(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.isFieldEditor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFieldEditor", set))]
    pub fn set_is_field_editor(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.usesFontPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFontPanel"))]
    pub fn uses_font_panel(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.usesFontPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFontPanel", set))]
    pub fn set_uses_font_panel(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.isRulerVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRulerVisible"))]
    pub fn is_ruler_visible(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.isRulerVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRulerVisible", set))]
    pub fn set_is_ruler_visible(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.setSelectedRange(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setSelectedRange(_:)"))]
    pub fn set_selected_range(&self, char_range: NsRange) {
        let _ = char_range;
        match self.absent {}
    }

    /// `AppKit.NSTextView.allowedInputSourceLocales`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedInputSourceLocales"))]
    pub fn allowed_input_source_locales(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.allowedInputSourceLocales`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowedInputSourceLocales", set)
    )]
    pub fn set_allowed_input_source_locales(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.isWritingToolsActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isWritingToolsActive"))]
    pub fn is_writing_tools_active(&self) -> bool {
        match self.absent {}
    }
}
