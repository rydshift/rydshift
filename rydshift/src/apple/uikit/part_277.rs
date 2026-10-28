// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSearchBar {
    /// `UIKit.UISearchBar.positionAdjustment(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "positionAdjustment(for:)"))]
    pub fn position_adjustment(&self, icon: UiSearchBarIcon) -> UiOffset {
        let _ = icon;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.isLookToDictateEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLookToDictateEnabled"))]
    pub fn is_look_to_dictate_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.isLookToDictateEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isLookToDictateEnabled", set)
    )]
    pub fn set_is_look_to_dictate_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.barPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barPosition"))]
    pub fn bar_position(&self) -> UiBarPosition {
        match self.absent {}
    }

    /// `UIKit.UISearchBar.autocapitalizationType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autocapitalizationType"))]
    pub fn autocapitalization_type(&self) -> UiTextAutocapitalizationType {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.autocapitalizationType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "autocapitalizationType", set)
    )]
    pub fn set_autocapitalization_type(&self, value: UiTextAutocapitalizationType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.autocorrectionType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autocorrectionType"))]
    pub fn autocorrection_type(&self) -> UiTextAutocorrectionType {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.autocorrectionType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autocorrectionType", set))]
    pub fn set_autocorrection_type(&self, value: UiTextAutocorrectionType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.spellCheckingType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "spellCheckingType"))]
    pub fn spell_checking_type(&self) -> UiTextSpellCheckingType {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.spellCheckingType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "spellCheckingType", set))]
    pub fn set_spell_checking_type(&self, value: UiTextSpellCheckingType) {
        let _ = value;
        match self.absent {}
    }
}

impl UiSearchBar {
    /// `UIKit.UISearchBar.smartQuotesType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "smartQuotesType"))]
    pub fn smart_quotes_type(&self) -> UiTextSmartQuotesType {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.smartQuotesType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "smartQuotesType", set))]
    pub fn set_smart_quotes_type(&self, value: UiTextSmartQuotesType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.smartDashesType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "smartDashesType"))]
    pub fn smart_dashes_type(&self) -> UiTextSmartDashesType {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.smartDashesType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "smartDashesType", set))]
    pub fn set_smart_dashes_type(&self, value: UiTextSmartDashesType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.smartInsertDeleteType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "smartInsertDeleteType"))]
    pub fn smart_insert_delete_type(&self) -> UiTextSmartInsertDeleteType {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.smartInsertDeleteType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "smartInsertDeleteType", set)
    )]
    pub fn set_smart_insert_delete_type(&self, value: UiTextSmartInsertDeleteType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.inlinePredictionType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inlinePredictionType"))]
    pub fn inline_prediction_type(&self) -> UiTextInlinePredictionType {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.inlinePredictionType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inlinePredictionType", set))]
    pub fn set_inline_prediction_type(&self, value: UiTextInlinePredictionType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.mathExpressionCompletionType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "mathExpressionCompletionType")
    )]
    pub fn math_expression_completion_type(&self) -> UiTextMathExpressionCompletionType {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.mathExpressionCompletionType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "mathExpressionCompletionType", set)
    )]
    pub fn set_math_expression_completion_type(&self, value: UiTextMathExpressionCompletionType) {
        let _ = value;
        match self.absent {}
    }
}

impl UiSearchBar {
    /// `UIKit.UISearchBar.keyboardType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyboardType"))]
    pub fn keyboard_type(&self) -> UiKeyboardType {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.keyboardType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyboardType", set))]
    pub fn set_keyboard_type(&self, value: UiKeyboardType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.keyboardAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyboardAppearance"))]
    pub fn keyboard_appearance(&self) -> UiKeyboardAppearance {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.keyboardAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyboardAppearance", set))]
    pub fn set_keyboard_appearance(&self, value: UiKeyboardAppearance) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.returnKeyType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "returnKeyType"))]
    pub fn return_key_type(&self) -> UiReturnKeyType {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.returnKeyType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "returnKeyType", set))]
    pub fn set_return_key_type(&self, value: UiReturnKeyType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.enablesReturnKeyAutomatically`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "enablesReturnKeyAutomatically")
    )]
    pub fn enables_return_key_automatically(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.enablesReturnKeyAutomatically`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "enablesReturnKeyAutomatically", set)
    )]
    pub fn set_enables_return_key_automatically(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.isSecureTextEntry`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSecureTextEntry"))]
    pub fn is_secure_text_entry(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.isSecureTextEntry`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSecureTextEntry", set))]
    pub fn set_is_secure_text_entry(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
