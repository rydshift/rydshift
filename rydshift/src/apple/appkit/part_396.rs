// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSpellChecker {
    /// `AppKit.NSSpellChecker.isAutomaticPeriodSubstitutionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isAutomaticPeriodSubstitutionEnabled")
    )]
    pub fn is_automatic_period_substitution_enabled(platform: Platform) -> bool {
        platform.never()
    }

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
}

impl NsSpellChecker {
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
    rydshift_tool::apple(raw = "AppKit.NSSpellChecker.CorrectionIndicatorType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSpellCheckerCorrectionIndicatorType(pub isize);

impl NsSpellCheckerCorrectionIndicatorType {
    /// `AppKit.NSSpellChecker.CorrectionIndicatorType.default`.
    pub const DEFAULT: NsSpellCheckerCorrectionIndicatorType =
        NsSpellCheckerCorrectionIndicatorType(0);

    /// `AppKit.NSSpellChecker.CorrectionIndicatorType.reversion`.
    pub const REVERSION: NsSpellCheckerCorrectionIndicatorType =
        NsSpellCheckerCorrectionIndicatorType(1);

    /// `AppKit.NSSpellChecker.CorrectionIndicatorType.guesses`.
    pub const GUESSES: NsSpellCheckerCorrectionIndicatorType =
        NsSpellCheckerCorrectionIndicatorType(2);
}

/// `AppKit.NSSpellChecker.CorrectionResponse`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSSpellChecker.CorrectionResponse")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSpellCheckerCorrectionResponse(pub isize);

impl NsSpellCheckerCorrectionResponse {
    /// `AppKit.NSSpellChecker.CorrectionResponse.none`.
    pub const NONE: NsSpellCheckerCorrectionResponse = NsSpellCheckerCorrectionResponse(0);

    /// `AppKit.NSSpellChecker.CorrectionResponse.accepted`.
    pub const ACCEPTED: NsSpellCheckerCorrectionResponse = NsSpellCheckerCorrectionResponse(1);

    /// `AppKit.NSSpellChecker.CorrectionResponse.rejected`.
    pub const REJECTED: NsSpellCheckerCorrectionResponse = NsSpellCheckerCorrectionResponse(2);

    /// `AppKit.NSSpellChecker.CorrectionResponse.ignored`.
    pub const IGNORED: NsSpellCheckerCorrectionResponse = NsSpellCheckerCorrectionResponse(3);

    /// `AppKit.NSSpellChecker.CorrectionResponse.edited`.
    pub const EDITED: NsSpellCheckerCorrectionResponse = NsSpellCheckerCorrectionResponse(4);

    /// `AppKit.NSSpellChecker.CorrectionResponse.reverted`.
    pub const REVERTED: NsSpellCheckerCorrectionResponse = NsSpellCheckerCorrectionResponse(5);
}

/// `AppKit.NSSpellChecker.OptionKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSSpellChecker.OptionKey")
)]
pub struct NsSpellCheckerOptionKey {
    pub(crate) absent: Absent,
}

impl Clone for NsSpellCheckerOptionKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
