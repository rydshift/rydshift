// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSpellChecker {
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

    /// `AppKit.NSSpellChecker.isAutomaticPeriodSubstitutionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isAutomaticPeriodSubstitutionEnabled")
    )]
    pub fn is_automatic_period_substitution_enabled(platform: Platform) -> bool {
        platform.never()
    }
}

impl NsSpellChecker {
    /// `AppKit.NSSpellChecker.isAutomaticTextCompletionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isAutomaticTextCompletionEnabled")
    )]
    pub fn is_automatic_text_completion_enabled(platform: Platform) -> bool {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.isAutomaticInlinePredictionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isAutomaticInlinePredictionEnabled")
    )]
    pub fn is_automatic_inline_prediction_enabled(platform: Platform) -> bool {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.language()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "language()"))]
    pub fn language(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.setLanguage(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setLanguage(_:)"))]
    pub fn set_language(&self, language: &str) -> bool {
        let _ = language;
        match self.absent {}
    }

    /// `AppKit.NSSpellChecker.didChangeAutomaticSpellingCorrectionNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeAutomaticSpellingCorrectionNotification")
    )]
    pub fn did_change_automatic_spelling_correction_notification(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.didChangeAutomaticTextReplacementNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeAutomaticTextReplacementNotification")
    )]
    pub fn did_change_automatic_text_replacement_notification(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.didChangeAutomaticQuoteSubstitutionNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeAutomaticQuoteSubstitutionNotification")
    )]
    pub fn did_change_automatic_quote_substitution_notification(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.didChangeAutomaticDashSubstitutionNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeAutomaticDashSubstitutionNotification")
    )]
    pub fn did_change_automatic_dash_substitution_notification(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.didChangeAutomaticCapitalizationNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeAutomaticCapitalizationNotification")
    )]
    pub fn did_change_automatic_capitalization_notification(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.didChangeAutomaticPeriodSubstitutionNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeAutomaticPeriodSubstitutionNotification")
    )]
    pub fn did_change_automatic_period_substitution_notification(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }
}

impl NsSpellChecker {
    /// `AppKit.NSSpellChecker.didChangeAutomaticTextCompletionNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeAutomaticTextCompletionNotification")
    )]
    pub fn did_change_automatic_text_completion_notification(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSSpellChecker.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsSpellChecker {
        platform.never()
    }
}

/// `AppKit.NSSpellChecker.CorrectionIndicatorType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSSpellChecker.CorrectionIndicatorType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsSpellCheckerCorrectionIndicatorType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "reversion"))]
    Reversion,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "guesses"))]
    Guesses,
}

/// `AppKit.NSSpellChecker.CorrectionResponse`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSSpellChecker.CorrectionResponse")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsSpellCheckerCorrectionResponse {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "accepted"))]
    Accepted,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rejected"))]
    Rejected,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "ignored"))]
    Ignored,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "edited"))]
    Edited,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "reverted"))]
    Reverted,
}
