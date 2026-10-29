// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSpellChecker {
    /// `AppKit.NSSpellChecker.language(forWordRange:in:orthography:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "language(forWordRange:in:orthography:)")
    )]
    pub fn language_for_word_range_in_orthography(
        &self,
        range: NsRange,
        string: &str,
        orthography: Option<&NsOrthography>,
    ) -> Option<String> {
        let _ = (range, string, orthography);
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.closeSpellDocument(withTag:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "closeSpellDocument(withTag:)")
    )]
    pub fn close_spell_document(&self, tag: isize) {
        let _ = tag;
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.record(_:toCorrection:forWord:language:inSpellDocumentWithTag:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "record(_:toCorrection:forWord:language:inSpellDocumentWithTag:)"
        )
    )]
    pub fn record(
        &self,
        response: NsSpellCheckerCorrectionResponse,
        correction: &str,
        word: &str,
        language: Option<&str>,
        tag: isize,
    ) {
        let _ = (response, correction, word, language, tag);
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.dismissCorrectionIndicator(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dismissCorrectionIndicator(for:)")
    )]
    pub fn dismiss_correction_indicator(&self, view: &NsView) {
        let _ = view;
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.showInlinePrediction(forCandidates:client:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "showInlinePrediction(forCandidates:client:)")
    )]
    pub fn show_inline_prediction(
        &self,
        candidates: &[&NsTextCheckingResult],
        client: &AnyNsTextInputClient,
    ) {
        let _ = (candidates, client);
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.preventsAutocorrection(before:language:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "preventsAutocorrection(before:language:)")
    )]
    pub fn prevents_autocorrection(&self, string: &str, language: Option<&str>) -> bool {
        let _ = (string, language);
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.deletesAutospaceBetweenString(_:andString:language:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "deletesAutospaceBetweenString(_:andString:language:)")
    )]
    pub fn deletes_autospace_between_string(
        &self,
        preceding_string: &str,
        following_string: &str,
        language: Option<&str>,
    ) -> bool {
        let _ = (preceding_string, following_string, language);
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.availableLanguages`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "availableLanguages"))]
    pub fn available_languages(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.userPreferredLanguages`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userPreferredLanguages"))]
    pub fn user_preferred_languages(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.automaticallyIdentifiesLanguages`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyIdentifiesLanguages")
    )]
    pub fn automatically_identifies_languages(&self) -> bool {
        match self.absent {}
    }
}

impl NsSpellChecker {
    /// Sets `AppKit.NSSpellChecker.automaticallyIdentifiesLanguages`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyIdentifiesLanguages", set)
    )]
    pub fn set_automatically_identifies_languages(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.setWordFieldStringValue(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setWordFieldStringValue(_:)"))]
    pub fn set_word_field_string_value(&self, string: &str) {
        let _ = string;
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.learnWord(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "learnWord(_:)"))]
    pub fn learn_word(&self, word: &str) {
        let _ = word;
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.hasLearnedWord(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hasLearnedWord(_:)"))]
    pub fn has_learned_word(&self, word: &str) -> bool {
        let _ = word;
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.unlearnWord(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unlearnWord(_:)"))]
    pub fn unlearn_word(&self, word: &str) {
        let _ = word;
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.isAutomaticTextReplacementEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isAutomaticTextReplacementEnabled")
    )]
    pub fn is_automatic_text_replacement_enabled(platform: Platform) -> bool {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.isAutomaticSpellingCorrectionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isAutomaticSpellingCorrectionEnabled")
    )]
    pub fn is_automatic_spelling_correction_enabled(platform: Platform) -> bool {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.isAutomaticQuoteSubstitutionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isAutomaticQuoteSubstitutionEnabled")
    )]
    pub fn is_automatic_quote_substitution_enabled(platform: Platform) -> bool {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.isAutomaticDashSubstitutionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isAutomaticDashSubstitutionEnabled")
    )]
    pub fn is_automatic_dash_substitution_enabled(platform: Platform) -> bool {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.isAutomaticCapitalizationEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isAutomaticCapitalizationEnabled")
    )]
    pub fn is_automatic_capitalization_enabled(platform: Platform) -> bool {
        platform.never()
    }
}
