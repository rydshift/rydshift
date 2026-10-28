// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiTextField {
    /// Sets `UIKit.UITextField.returnKeyType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "returnKeyType", set))]
    pub fn set_return_key_type(&self, value: UiReturnKeyType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.enablesReturnKeyAutomatically`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "enablesReturnKeyAutomatically")
    )]
    pub fn enables_return_key_automatically(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.enablesReturnKeyAutomatically`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "enablesReturnKeyAutomatically", set)
    )]
    pub fn set_enables_return_key_automatically(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.isSecureTextEntry`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSecureTextEntry"))]
    pub fn is_secure_text_entry(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.isSecureTextEntry`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSecureTextEntry", set))]
    pub fn set_is_secure_text_entry(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.textContentType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContentType"))]
    pub fn text_content_type(&self) -> Option<UiTextContentType> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.textContentType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContentType", set))]
    pub fn set_text_content_type(&self, value: Option<&UiTextContentType>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.passwordRules`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "passwordRules"))]
    pub fn password_rules(&self) -> Option<UiTextInputPasswordRules> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.passwordRules`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "passwordRules", set))]
    pub fn set_password_rules(&self, value: Option<&UiTextInputPasswordRules>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.writingToolsBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "writingToolsBehavior"))]
    pub fn writing_tools_behavior(&self) -> UiWritingToolsBehavior {
        match self.absent {}
    }
}
