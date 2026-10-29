// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiTextField {
    /// `UIKit.UITextField.insertTextPlaceholder(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertTextPlaceholder(with:)")
    )]
    pub fn insert_text_placeholder(&self, size: CgSize) -> UiTextPlaceholder {
        let _ = size;
        match self.absent {}
    }

    /// `UIKit.UITextField.remove(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(_:)"))]
    pub fn remove(&self, text_placeholder: &UiTextPlaceholder) {
        let _ = text_placeholder;
        match self.absent {}
    }

    /// `UIKit.UITextField.beginFloatingCursor(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginFloatingCursor(at:)"))]
    pub fn begin_floating_cursor(&self, point: CgPoint) {
        let _ = point;
        match self.absent {}
    }

    /// `UIKit.UITextField.updateFloatingCursor(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateFloatingCursor(at:)"))]
    pub fn update_floating_cursor(&self, point: CgPoint) {
        let _ = point;
        match self.absent {}
    }

    /// `UIKit.UITextField.endFloatingCursor()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endFloatingCursor()"))]
    pub fn end_floating_cursor(&self) {
        match self.absent {}
    }

    /// `UIKit.UITextField.caretTransform(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "caretTransform(for:)"))]
    pub fn caret_transform(&self, position: &UiTextPosition) -> CgAffineTransform {
        let _ = position;
        match self.absent {}
    }

    /// `UIKit.UITextField.editMenu(for:suggestedActions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "editMenu(for:suggestedActions:)")
    )]
    pub fn edit_menu(
        &self,
        text_range: &UiTextRange,
        suggested_actions: &[&UiMenuElement],
    ) -> Option<UiMenu> {
        let _ = (text_range, suggested_actions);
        match self.absent {}
    }

    /// `UIKit.UITextField.willPresentEditMenu(animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "willPresentEditMenu(animator:)")
    )]
    pub fn will_present_edit_menu(&self, animator: &AnyUiEditMenuInteractionAnimating) {
        let _ = animator;
        match self.absent {}
    }

    /// `UIKit.UITextField.willDismissEditMenu(animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "willDismissEditMenu(animator:)")
    )]
    pub fn will_dismiss_edit_menu(&self, animator: &AnyUiEditMenuInteractionAnimating) {
        let _ = animator;
        match self.absent {}
    }

    /// `UIKit.UITextField.supportsAdaptiveImageGlyph`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "supportsAdaptiveImageGlyph")
    )]
    pub fn supports_adaptive_image_glyph(&self) -> bool {
        match self.absent {}
    }
}
