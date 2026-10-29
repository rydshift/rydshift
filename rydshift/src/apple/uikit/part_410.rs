// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextField {
    /// Sets `UIKit.UITextField.supportsAdaptiveImageGlyph`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "supportsAdaptiveImageGlyph", set)
    )]
    pub fn set_supports_adaptive_image_glyph(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.insert(_:replacementRange:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insert(_:replacementRange:)"))]
    pub fn insert(
        &self,
        adaptive_image_glyph: &NsAdaptiveImageGlyph,
        replacement_range: &UiTextRange,
    ) {
        let _ = (adaptive_image_glyph, replacement_range);
        match self.absent {}
    }

    /// `UIKit.UITextField.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable"))]
    pub fn is_editable(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UITextField.insertAttributedText(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertAttributedText(_:)"))]
    pub fn insert_attributed_text(&self, string: &NsAttributedString) {
        let _ = string;
        match self.absent {}
    }

    /// `UIKit.UITextField.attributedText(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "attributedText(in:)"))]
    pub fn attributed_text_in(&self, range: &UiTextRange) -> NsAttributedString {
        let _ = range;
        match self.absent {}
    }

    /// `UIKit.UITextField.replace(_:withAttributedText:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "replace(_:withAttributedText:)")
    )]
    pub fn replace_with_attributed_text(
        &self,
        range: &UiTextRange,
        attributed_text: &NsAttributedString,
    ) {
        let _ = (range, attributed_text);
        match self.absent {}
    }

    /// `UIKit.UITextField.willPresentWritingTools()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willPresentWritingTools()"))]
    pub fn will_present_writing_tools(&self) {
        match self.absent {}
    }

    /// `UIKit.UITextField.didDismissWritingTools()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didDismissWritingTools()"))]
    pub fn did_dismiss_writing_tools(&self) {
        match self.absent {}
    }

    /// `UIKit.UITextField.unobscuredContentRect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "unobscuredContentRect",
            available = "iOS 26.4, macCatalyst 26.4"
        )
    )]
    pub fn unobscured_content_rect(&self, since: SinceIos26_4Catalyst26_4) -> CgRect {
        let _ = since;
        match self.absent {}
    }

    /// `UIKit.UITextField.autocapitalizationType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autocapitalizationType"))]
    pub fn autocapitalization_type(&self) -> UiTextAutocapitalizationType {
        match self.absent {}
    }
}

impl UiTextField {
    /// Sets `UIKit.UITextField.autocapitalizationType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "autocapitalizationType", set)
    )]
    pub fn set_autocapitalization_type(&self, value: UiTextAutocapitalizationType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.autocorrectionType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autocorrectionType"))]
    pub fn autocorrection_type(&self) -> UiTextAutocorrectionType {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.autocorrectionType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autocorrectionType", set))]
    pub fn set_autocorrection_type(&self, value: UiTextAutocorrectionType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.spellCheckingType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "spellCheckingType"))]
    pub fn spell_checking_type(&self) -> UiTextSpellCheckingType {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.spellCheckingType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "spellCheckingType", set))]
    pub fn set_spell_checking_type(&self, value: UiTextSpellCheckingType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.smartQuotesType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "smartQuotesType"))]
    pub fn smart_quotes_type(&self) -> UiTextSmartQuotesType {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.smartQuotesType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "smartQuotesType", set))]
    pub fn set_smart_quotes_type(&self, value: UiTextSmartQuotesType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.smartDashesType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "smartDashesType"))]
    pub fn smart_dashes_type(&self) -> UiTextSmartDashesType {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.smartDashesType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "smartDashesType", set))]
    pub fn set_smart_dashes_type(&self, value: UiTextSmartDashesType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.smartInsertDeleteType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "smartInsertDeleteType"))]
    pub fn smart_insert_delete_type(&self) -> UiTextSmartInsertDeleteType {
        match self.absent {}
    }
}

impl UiTextField {
    /// Sets `UIKit.UITextField.smartInsertDeleteType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "smartInsertDeleteType", set)
    )]
    pub fn set_smart_insert_delete_type(&self, value: UiTextSmartInsertDeleteType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.inlinePredictionType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inlinePredictionType"))]
    pub fn inline_prediction_type(&self) -> UiTextInlinePredictionType {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.inlinePredictionType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inlinePredictionType", set))]
    pub fn set_inline_prediction_type(&self, value: UiTextInlinePredictionType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.mathExpressionCompletionType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "mathExpressionCompletionType")
    )]
    pub fn math_expression_completion_type(&self) -> UiTextMathExpressionCompletionType {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.mathExpressionCompletionType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "mathExpressionCompletionType", set)
    )]
    pub fn set_math_expression_completion_type(&self, value: UiTextMathExpressionCompletionType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.keyboardType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyboardType"))]
    pub fn keyboard_type(&self) -> UiKeyboardType {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.keyboardType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyboardType", set))]
    pub fn set_keyboard_type(&self, value: UiKeyboardType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.keyboardAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyboardAppearance"))]
    pub fn keyboard_appearance(&self) -> UiKeyboardAppearance {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.keyboardAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyboardAppearance", set))]
    pub fn set_keyboard_appearance(&self, value: UiKeyboardAppearance) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.returnKeyType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "returnKeyType"))]
    pub fn return_key_type(&self) -> UiReturnKeyType {
        match self.absent {}
    }
}
