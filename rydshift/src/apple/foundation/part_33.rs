// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl LocaleLanguageCode {
    /// `Foundation.Locale.LanguageCode.swedish`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "swedish"))]
    pub fn swedish(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.tagalog`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tagalog"))]
    pub fn tagalog(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.tajik`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tajik"))]
    pub fn tajik(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.tamil`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tamil"))]
    pub fn tamil(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.telugu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "telugu"))]
    pub fn telugu(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.thai`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "thai"))]
    pub fn thai(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.tibetan`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tibetan"))]
    pub fn tibetan(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.tongan`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tongan"))]
    pub fn tongan(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.turkish`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "turkish"))]
    pub fn turkish(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.turkmen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "turkmen"))]
    pub fn turkmen(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }
}

impl LocaleLanguageCode {
    /// `Foundation.Locale.LanguageCode.ukrainian`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ukrainian"))]
    pub fn ukrainian(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.urdu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "urdu"))]
    pub fn urdu(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.uyghur`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "uyghur"))]
    pub fn uyghur(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.uzbek`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "uzbek"))]
    pub fn uzbek(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.vietnamese`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "vietnamese"))]
    pub fn vietnamese(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.welsh`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "welsh"))]
    pub fn welsh(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.yiddish`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "yiddish"))]
    pub fn yiddish(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.isISOLanguage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isISOLanguage"))]
    pub fn is_iso_language(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Locale.LanguageCode.isoLanguageCodes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isoLanguageCodes"))]
    pub fn iso_language_codes(platform: Platform) -> Vec<LocaleLanguageCode> {
        platform.never()
    }
}

/// `Foundation.Locale.Language.Components`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Locale.Language.Components")
)]
pub struct LocaleLanguageComponents {
    pub(crate) absent: Absent,
}

impl Clone for LocaleLanguageComponents {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LocaleLanguageComponents {
    /// `Foundation.Locale.Language.Components.languageCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "languageCode"))]
    pub fn language_code(&self) -> Option<LocaleLanguageCode> {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Language.Components.languageCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "languageCode", set))]
    pub fn set_language_code(&mut self, value: Option<&LocaleLanguageCode>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Language.Components.script`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "script"))]
    pub fn script(&self) -> Option<LocaleScript> {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Language.Components.script`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "script", set))]
    pub fn set_script(&mut self, value: Option<&LocaleScript>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Language.Components.region`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "region"))]
    pub fn region(&self) -> Option<LocaleRegion> {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Language.Components.region`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "region", set))]
    pub fn set_region(&mut self, value: Option<&LocaleRegion>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Language.Components.init(languageCode:script:region:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(languageCode:script:region:)")
    )]
    pub fn with_language_code_script_region(
        platform: Platform,
        language_code: Option<&LocaleLanguageCode>,
        script: Option<&LocaleScript>,
        region: Option<&LocaleRegion>,
    ) -> LocaleLanguageComponents {
        let _ = (language_code, script, region);
        platform.never()
    }

    /// `Foundation.Locale.Language.Components.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Locale.Language.Components.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(platform: Platform, identifier: &str) -> LocaleLanguageComponents {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.Locale.Language.Components.init(language:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(language:)"))]
    pub fn with_language(
        platform: Platform,
        language: &LocaleLanguage,
    ) -> LocaleLanguageComponents {
        let _ = language;
        platform.never()
    }
}
