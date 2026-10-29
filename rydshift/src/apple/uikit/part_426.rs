// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextField {
    /// `UIKit.UITextField.textDragDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textDragDelegate"))]
    pub fn text_drag_delegate(&self) -> Option<AnyUiTextDragDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.textDragDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textDragDelegate", set))]
    pub fn set_text_drag_delegate(&self, value: Option<&AnyUiTextDragDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.textDragInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textDragInteraction"))]
    pub fn text_drag_interaction(&self) -> Option<UiDragInteraction> {
        match self.absent {}
    }

    /// `UIKit.UITextField.isTextDragActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTextDragActive"))]
    pub fn is_text_drag_active(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UITextField.textDragOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textDragOptions"))]
    pub fn text_drag_options(&self) -> UiTextDragOptions {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.textDragOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textDragOptions", set))]
    pub fn set_text_drag_options(&self, value: UiTextDragOptions) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.textDropDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textDropDelegate"))]
    pub fn text_drop_delegate(&self) -> Option<AnyUiTextDropDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.textDropDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textDropDelegate", set))]
    pub fn set_text_drop_delegate(&self, value: Option<&AnyUiTextDropDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.textDropInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textDropInteraction"))]
    pub fn text_drop_interaction(&self) -> Option<UiDropInteraction> {
        match self.absent {}
    }

    /// `UIKit.UITextField.isTextDropActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTextDropActive"))]
    pub fn is_text_drop_active(&self) -> bool {
        match self.absent {}
    }
}

impl UiTextField {
    /// `UIKit.UITextField.text(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "text(in:)"))]
    pub fn text_in(&self, range: &UiTextRange) -> Option<String> {
        let _ = range;
        match self.absent {}
    }

    /// `UIKit.UITextField.replace(_:withText:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replace(_:withText:)"))]
    pub fn replace_with_text(&self, range: &UiTextRange, text: &str) {
        let _ = (range, text);
        match self.absent {}
    }

    /// `UIKit.UITextField.selectedTextRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedTextRange"))]
    pub fn selected_text_range(&self) -> Option<UiTextRange> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.selectedTextRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedTextRange", set))]
    pub fn set_selected_text_range(&self, value: Option<&UiTextRange>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.markedTextRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "markedTextRange"))]
    pub fn marked_text_range(&self) -> Option<UiTextRange> {
        match self.absent {}
    }

    /// `UIKit.UITextField.setMarkedText(_:selectedRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setMarkedText(_:selectedRange:)")
    )]
    pub fn set_marked_text(&self, marked_text: Option<&str>, selected_range: NsRange) {
        let _ = (marked_text, selected_range);
        match self.absent {}
    }

    /// `UIKit.UITextField.unmarkText()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unmarkText()"))]
    pub fn unmark_text(&self) {
        match self.absent {}
    }

    /// `UIKit.UITextField.beginningOfDocument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "beginningOfDocument"))]
    pub fn beginning_of_document(&self) -> UiTextPosition {
        match self.absent {}
    }

    /// `UIKit.UITextField.endOfDocument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endOfDocument"))]
    pub fn end_of_document(&self) -> UiTextPosition {
        match self.absent {}
    }

    /// `UIKit.UITextField.textRange(from:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textRange(from:to:)"))]
    pub fn text_range(
        &self,
        from_position: &UiTextPosition,
        to_position: &UiTextPosition,
    ) -> Option<UiTextRange> {
        let _ = (from_position, to_position);
        match self.absent {}
    }
}
