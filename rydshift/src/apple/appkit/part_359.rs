// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSpellChecker {
    /// `AppKit.NSSpellChecker.substitutionsPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "substitutionsPanel"))]
    pub fn substitutions_panel(&self) -> NsPanel {
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.substitutionsPanelAccessoryViewController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "substitutionsPanelAccessoryViewController")
    )]
    pub fn substitutions_panel_accessory_view_controller(&self) -> Option<NsViewController> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSpellChecker.substitutionsPanelAccessoryViewController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "substitutionsPanelAccessoryViewController", set)
    )]
    pub fn set_substitutions_panel_accessory_view_controller(
        &self,
        value: Option<&NsViewController>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.updatePanels()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updatePanels()"))]
    pub fn update_panels(&self) {
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.ignoreWord(_:inSpellDocumentWithTag:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "ignoreWord(_:inSpellDocumentWithTag:)")
    )]
    pub fn ignore_word(&self, word_to_ignore: &str, tag: isize) {
        let _ = (word_to_ignore, tag);
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.ignoredWords(inSpellDocumentWithTag:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "ignoredWords(inSpellDocumentWithTag:)")
    )]
    pub fn ignored_words(&self, tag: isize) -> Option<Vec<String>> {
        let _ = tag;
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.setIgnoredWords(_:inSpellDocumentWithTag:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setIgnoredWords(_:inSpellDocumentWithTag:)")
    )]
    pub fn set_ignored_words(&self, words: &[&str], tag: isize) {
        let _ = (words, tag);
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.guesses(forWordRange:in:language:inSpellDocumentWithTag:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "guesses(forWordRange:in:language:inSpellDocumentWithTag:)")
    )]
    pub fn guesses(
        &self,
        range: NsRange,
        string: &str,
        language: Option<&str>,
        tag: isize,
    ) -> Option<Vec<String>> {
        let _ = (range, string, language, tag);
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.correction(forWordRange:in:language:inSpellDocumentWithTag:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "correction(forWordRange:in:language:inSpellDocumentWithTag:)"
        )
    )]
    pub fn correction(
        &self,
        range: NsRange,
        string: &str,
        language: &str,
        tag: isize,
    ) -> Option<String> {
        let _ = (range, string, language, tag);
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.completions(forPartialWordRange:in:language:inSpellDocumentWithTag:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "completions(forPartialWordRange:in:language:inSpellDocumentWithTag:)"
        )
    )]
    pub fn completions(
        &self,
        range: NsRange,
        string: &str,
        language: Option<&str>,
        tag: isize,
    ) -> Option<Vec<String>> {
        let _ = (range, string, language, tag);
        match self.absent {}
    }
}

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

    /// Sets `AppKit.NSSpellChecker.automaticallyIdentifiesLanguages`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyIdentifiesLanguages", set)
    )]
    pub fn set_automatically_identifies_languages(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
