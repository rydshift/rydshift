// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiTextField {
    /// `UIKit.UITextField.position(from:offset:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "position(from:offset:)"))]
    pub fn position_from_offset(
        &self,
        position: &UiTextPosition,
        offset: isize,
    ) -> Option<UiTextPosition> {
        let _ = (position, offset);
        match self.absent {}
    }

    /// `UIKit.UITextField.position(from:in:offset:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "position(from:in:offset:)"))]
    pub fn position_from_in_offset(
        &self,
        position: &UiTextPosition,
        direction: UiTextLayoutDirection,
        offset: isize,
    ) -> Option<UiTextPosition> {
        let _ = (position, direction, offset);
        match self.absent {}
    }

    /// `UIKit.UITextField.compare(_:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:to:)"))]
    pub fn compare(&self, position: &UiTextPosition, other: &UiTextPosition) -> ComparisonResult {
        let _ = (position, other);
        match self.absent {}
    }

    /// `UIKit.UITextField.offset(from:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "offset(from:to:)"))]
    pub fn offset(&self, from: &UiTextPosition, to_position: &UiTextPosition) -> isize {
        let _ = (from, to_position);
        match self.absent {}
    }

    /// `UIKit.UITextField.inputDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputDelegate"))]
    pub fn input_delegate(&self) -> Option<AnyUiTextInputDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.inputDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputDelegate", set))]
    pub fn set_input_delegate(&self, value: Option<&AnyUiTextInputDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.tokenizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tokenizer"))]
    pub fn tokenizer(&self) -> AnyUiTextInputTokenizer {
        match self.absent {}
    }

    /// `UIKit.UITextField.position(within:farthestIn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "position(within:farthestIn:)")
    )]
    pub fn position_within_farthest_in(
        &self,
        range: &UiTextRange,
        direction: UiTextLayoutDirection,
    ) -> Option<UiTextPosition> {
        let _ = (range, direction);
        match self.absent {}
    }

    /// `UIKit.UITextField.characterRange(byExtending:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "characterRange(byExtending:in:)")
    )]
    pub fn character_range_by_extending_in(
        &self,
        position: &UiTextPosition,
        direction: UiTextLayoutDirection,
    ) -> Option<UiTextRange> {
        let _ = (position, direction);
        match self.absent {}
    }

    /// `UIKit.UITextField.baseWritingDirection(for:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "baseWritingDirection(for:in:)")
    )]
    pub fn base_writing_direction(
        &self,
        position: &UiTextPosition,
        direction: UiTextStorageDirection,
    ) -> NsWritingDirection {
        let _ = (position, direction);
        match self.absent {}
    }
}
