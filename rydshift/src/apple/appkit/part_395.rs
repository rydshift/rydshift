// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSpellChecker {
    /// `AppKit.NSSpellChecker.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(platform: Platform) -> NsSpellChecker {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.sharedSpellCheckerExists`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sharedSpellCheckerExists")
    )]
    pub fn shared_spell_checker_exists(platform: Platform) -> bool {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.uniqueSpellDocumentTag()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "uniqueSpellDocumentTag()")
    )]
    pub fn unique_spell_document_tag(platform: Platform) -> isize {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.checkSpelling(of:startingAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "checkSpelling(of:startingAt:)")
    )]
    pub fn check_spelling(&self, string_to_check: &str, starting_offset: isize) -> NsRange {
        let _ = (string_to_check, starting_offset);
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.countWords(in:language:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "countWords(in:language:)"))]
    pub fn count_words(&self, string_to_count: &str, language: Option<&str>) -> isize {
        let _ = (string_to_count, language);
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.userQuotesArray(forLanguage:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "userQuotesArray(forLanguage:)")
    )]
    pub fn user_quotes_array(&self, language: &str) -> Vec<String> {
        let _ = language;
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.updateSpellingPanel(withMisspelledWord:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateSpellingPanel(withMisspelledWord:)")
    )]
    pub fn update_spelling_panel(&self, word: &str) {
        let _ = word;
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.spellingPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "spellingPanel"))]
    pub fn spelling_panel(&self) -> NsPanel {
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.accessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryView"))]
    pub fn accessory_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSpellChecker.accessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryView", set))]
    pub fn set_accessory_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }
}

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
