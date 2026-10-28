// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextView {
    /// `UIKit.UITextView.selectionAffinity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionAffinity"))]
    pub fn selection_affinity(&self) -> UiTextStorageDirection {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.selectionAffinity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionAffinity", set))]
    pub fn set_selection_affinity(&self, value: UiTextStorageDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.insertDictationResult(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertDictationResult(_:)"))]
    pub fn insert_dictation_result(&self, dictation_result: &[&UiDictationPhrase]) {
        let _ = dictation_result;
        match self.absent {}
    }

    /// `UIKit.UITextView.dictationRecordingDidEnd()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dictationRecordingDidEnd()"))]
    pub fn dictation_recording_did_end(&self) {
        match self.absent {}
    }

    /// `UIKit.UITextView.dictationRecognitionFailed()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dictationRecognitionFailed()")
    )]
    pub fn dictation_recognition_failed(&self) {
        match self.absent {}
    }

    /// `UIKit.UITextView.frame(forDictationResultPlaceholder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "frame(forDictationResultPlaceholder:)")
    )]
    pub fn frame(&self, placeholder: &NsObject) -> CgRect {
        let _ = placeholder;
        match self.absent {}
    }

    /// `UIKit.UITextView.removeDictationResultPlaceholder(_:willInsertResult:)`.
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

    /// `UIKit.UITextView.insertText(_:alternatives:style:)`.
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

    /// `UIKit.UITextView.setAttributedMarkedText(_:selectedRange:)`.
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

    /// `UIKit.UITextView.insertTextPlaceholder(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertTextPlaceholder(with:)")
    )]
    pub fn insert_text_placeholder(&self, size: CgSize) -> UiTextPlaceholder {
        let _ = size;
        match self.absent {}
    }
}

impl UiTextView {
    /// `UIKit.UITextView.remove(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(_:)"))]
    pub fn remove(&self, text_placeholder: &UiTextPlaceholder) {
        let _ = text_placeholder;
        match self.absent {}
    }

    /// `UIKit.UITextView.beginFloatingCursor(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginFloatingCursor(at:)"))]
    pub fn begin_floating_cursor(&self, point: CgPoint) {
        let _ = point;
        match self.absent {}
    }

    /// `UIKit.UITextView.updateFloatingCursor(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateFloatingCursor(at:)"))]
    pub fn update_floating_cursor(&self, point: CgPoint) {
        let _ = point;
        match self.absent {}
    }

    /// `UIKit.UITextView.endFloatingCursor()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endFloatingCursor()"))]
    pub fn end_floating_cursor(&self) {
        match self.absent {}
    }

    /// `UIKit.UITextView.caretTransform(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "caretTransform(for:)"))]
    pub fn caret_transform(&self, position: &UiTextPosition) -> CgAffineTransform {
        let _ = position;
        match self.absent {}
    }

    /// `UIKit.UITextView.editMenu(for:suggestedActions:)`.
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

    /// `UIKit.UITextView.willPresentEditMenu(animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "willPresentEditMenu(animator:)")
    )]
    pub fn will_present_edit_menu(&self, animator: &AnyUiEditMenuInteractionAnimating) {
        let _ = animator;
        match self.absent {}
    }

    /// `UIKit.UITextView.willDismissEditMenu(animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "willDismissEditMenu(animator:)")
    )]
    pub fn will_dismiss_edit_menu(&self, animator: &AnyUiEditMenuInteractionAnimating) {
        let _ = animator;
        match self.absent {}
    }

    /// `UIKit.UITextView.supportsAdaptiveImageGlyph`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "supportsAdaptiveImageGlyph")
    )]
    pub fn supports_adaptive_image_glyph(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.supportsAdaptiveImageGlyph`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "supportsAdaptiveImageGlyph", set)
    )]
    pub fn set_supports_adaptive_image_glyph(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
