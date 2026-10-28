// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextField {
    /// `UIKit.UITextField.setBaseWritingDirection(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setBaseWritingDirection(_:for:)")
    )]
    pub fn set_base_writing_direction(
        &self,
        writing_direction: NsWritingDirection,
        range: &UiTextRange,
    ) {
        let _ = (writing_direction, range);
        match self.absent {}
    }

    /// `UIKit.UITextField.firstRect(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "firstRect(for:)"))]
    pub fn first_rect(&self, range: &UiTextRange) -> CgRect {
        let _ = range;
        match self.absent {}
    }

    /// `UIKit.UITextField.caretRect(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "caretRect(for:)"))]
    pub fn caret_rect(&self, position: &UiTextPosition) -> CgRect {
        let _ = position;
        match self.absent {}
    }

    /// `UIKit.UITextField.selectionRects(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectionRects(for:)"))]
    pub fn selection_rects(&self, range: &UiTextRange) -> Vec<UiTextSelectionRect> {
        let _ = range;
        match self.absent {}
    }

    /// `UIKit.UITextField.closestPosition(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "closestPosition(to:)"))]
    pub fn closest_position_to(&self, point: CgPoint) -> Option<UiTextPosition> {
        let _ = point;
        match self.absent {}
    }

    /// `UIKit.UITextField.closestPosition(to:within:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "closestPosition(to:within:)"))]
    pub fn closest_position_to_within(
        &self,
        point: CgPoint,
        range: &UiTextRange,
    ) -> Option<UiTextPosition> {
        let _ = (point, range);
        match self.absent {}
    }

    /// `UIKit.UITextField.characterRange(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "characterRange(at:)"))]
    pub fn character_range_at(&self, point: CgPoint) -> Option<UiTextRange> {
        let _ = point;
        match self.absent {}
    }

    /// `UIKit.UITextField.shouldChangeText(in:replacementText:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "shouldChangeText(in:replacementText:)")
    )]
    pub fn should_change_text(&self, range: &UiTextRange, text: &str) -> bool {
        let _ = (range, text);
        match self.absent {}
    }

    /// `UIKit.UITextField.position(within:atCharacterOffset:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "position(within:atCharacterOffset:)")
    )]
    pub fn position_within_at_character_offset(
        &self,
        range: &UiTextRange,
        offset: isize,
    ) -> Option<UiTextPosition> {
        let _ = (range, offset);
        match self.absent {}
    }

    /// `UIKit.UITextField.characterOffset(of:within:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "characterOffset(of:within:)"))]
    pub fn character_offset(&self, position: &UiTextPosition, range: &UiTextRange) -> isize {
        let _ = (position, range);
        match self.absent {}
    }
}

impl UiTextField {
    /// `UIKit.UITextField.textInputView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textInputView"))]
    pub fn text_input_view(&self) -> UiView {
        match self.absent {}
    }

    /// `UIKit.UITextField.selectionAffinity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionAffinity"))]
    pub fn selection_affinity(&self) -> UiTextStorageDirection {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.selectionAffinity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionAffinity", set))]
    pub fn set_selection_affinity(&self, value: UiTextStorageDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.insertDictationResult(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertDictationResult(_:)"))]
    pub fn insert_dictation_result(&self, dictation_result: &[&UiDictationPhrase]) {
        let _ = dictation_result;
        match self.absent {}
    }

    /// `UIKit.UITextField.dictationRecordingDidEnd()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dictationRecordingDidEnd()"))]
    pub fn dictation_recording_did_end(&self) {
        match self.absent {}
    }

    /// `UIKit.UITextField.dictationRecognitionFailed()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dictationRecognitionFailed()")
    )]
    pub fn dictation_recognition_failed(&self) {
        match self.absent {}
    }

    /// `UIKit.UITextField.frame(forDictationResultPlaceholder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "frame(forDictationResultPlaceholder:)")
    )]
    pub fn frame(&self, placeholder: &NsObject) -> CgRect {
        let _ = placeholder;
        match self.absent {}
    }

    /// `UIKit.UITextField.removeDictationResultPlaceholder(_:willInsertResult:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeDictationResultPlaceholder(_:willInsertResult:)")
    )]
    pub fn remove_dictation_result_placeholder(
        &self,
        placeholder: &NsObject,
        will_insert_result: bool,
    ) {
        let _ = (placeholder, will_insert_result);
        match self.absent {}
    }

    /// `UIKit.UITextField.insertText(_:alternatives:style:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertText(_:alternatives:style:)")
    )]
    pub fn insert_text_alternatives_style(
        &self,
        text: &str,
        alternatives: &[&str],
        style: UiTextAlternativeStyle,
    ) {
        let _ = (text, alternatives, style);
        match self.absent {}
    }

    /// `UIKit.UITextField.setAttributedMarkedText(_:selectedRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAttributedMarkedText(_:selectedRange:)")
    )]
    pub fn set_attributed_marked_text(
        &self,
        marked_text: Option<&NsAttributedString>,
        selected_range: NsRange,
    ) {
        let _ = (marked_text, selected_range);
        match self.absent {}
    }
}
