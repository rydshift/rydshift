// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextView {
    /// Sets `AppKit.NSTextView.isContinuousSpellCheckingEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isContinuousSpellCheckingEnabled", set)
    )]
    pub fn set_is_continuous_spell_checking_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.toggleContinuousSpellChecking(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "toggleContinuousSpellChecking(_:)")
    )]
    pub fn toggle_continuous_spell_checking(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.spellCheckerDocumentTag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "spellCheckerDocumentTag"))]
    pub fn spell_checker_document_tag(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTextView.isGrammarCheckingEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isGrammarCheckingEnabled"))]
    pub fn is_grammar_checking_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.isGrammarCheckingEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isGrammarCheckingEnabled", set)
    )]
    pub fn set_is_grammar_checking_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.toggleGrammarChecking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toggleGrammarChecking(_:)"))]
    pub fn toggle_grammar_checking(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.setSpellingState(_:range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setSpellingState(_:range:)"))]
    pub fn set_spelling_state(&self, value: isize, char_range: NsRange) {
        let _ = (value, char_range);
        match self.absent {}
    }

    /// `AppKit.NSTextView.shouldChangeText(inRanges:replacementStrings:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "shouldChangeText(inRanges:replacementStrings:)")
    )]
    pub fn should_change_text_in_ranges_replacement_strings(
        &self,
        affected_ranges: &[&NsValue],
        replacement_strings: Option<&[&str]>,
    ) -> bool {
        let _ = (affected_ranges, replacement_strings);
        match self.absent {}
    }

    /// `AppKit.NSTextView.rangesForUserTextChange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rangesForUserTextChange"))]
    pub fn ranges_for_user_text_change(&self) -> Option<Vec<NsValue>> {
        match self.absent {}
    }

    /// `AppKit.NSTextView.rangesForUserCharacterAttributeChange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "rangesForUserCharacterAttributeChange")
    )]
    pub fn ranges_for_user_character_attribute_change(&self) -> Option<Vec<NsValue>> {
        match self.absent {}
    }
}

impl NsTextView {
    /// `AppKit.NSTextView.rangesForUserParagraphAttributeChange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "rangesForUserParagraphAttributeChange")
    )]
    pub fn ranges_for_user_paragraph_attribute_change(&self) -> Option<Vec<NsValue>> {
        match self.absent {}
    }

    /// `AppKit.NSTextView.shouldChangeText(in:replacementString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "shouldChangeText(in:replacementString:)")
    )]
    pub fn should_change_text_in_replacement_string(
        &self,
        affected_char_range: NsRange,
        replacement_string: Option<&str>,
    ) -> bool {
        let _ = (affected_char_range, replacement_string);
        match self.absent {}
    }

    /// `AppKit.NSTextView.didChangeText()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didChangeText()"))]
    pub fn did_change_text(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextView.rangeForUserTextChange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rangeForUserTextChange"))]
    pub fn range_for_user_text_change(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSTextView.rangeForUserCharacterAttributeChange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "rangeForUserCharacterAttributeChange")
    )]
    pub fn range_for_user_character_attribute_change(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSTextView.rangeForUserParagraphAttributeChange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "rangeForUserParagraphAttributeChange")
    )]
    pub fn range_for_user_paragraph_attribute_change(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSTextView.allowsDocumentBackgroundColorChange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDocumentBackgroundColorChange")
    )]
    pub fn allows_document_background_color_change(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.allowsDocumentBackgroundColorChange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDocumentBackgroundColorChange", set)
    )]
    pub fn set_allows_document_background_color_change(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.defaultParagraphStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultParagraphStyle"))]
    pub fn default_paragraph_style(&self) -> Option<NsParagraphStyle> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.defaultParagraphStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "defaultParagraphStyle", set)
    )]
    pub fn set_default_paragraph_style(&self, value: Option<&NsParagraphStyle>) {
        let _ = value;
        match self.absent {}
    }
}
