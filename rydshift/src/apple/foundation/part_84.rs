// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl LocaleCurrency {
    /// `Foundation.Locale.Currency.init(stringLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringLiteral:)"))]
    pub fn with_string_literal(platform: Platform, value: &str) -> LocaleCurrency {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Locale.Currency.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Currency.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&mut self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Currency.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Locale.Currency.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, identifier: &str) -> LocaleCurrency {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.Locale.Currency.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Locale.Currency.isISOCurrency`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isISOCurrency"))]
    pub fn is_iso_currency(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Locale.Currency.unknown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unknown"))]
    pub fn unknown(platform: Platform) -> LocaleCurrency {
        platform.never()
    }

    /// `Foundation.Locale.Currency.isoCurrencies`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isoCurrencies"))]
    pub fn iso_currencies(platform: Platform) -> Vec<LocaleCurrency> {
        platform.never()
    }
}

/// `Foundation.Locale.HourCycle`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "Foundation.Locale.HourCycle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LocaleHourCycle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "zeroToEleven"))]
    ZeroToEleven,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "oneToTwelve"))]
    OneToTwelve,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "zeroToTwentyThree"))]
    ZeroToTwentyThree,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "oneToTwentyFour"))]
    OneToTwentyFour,
}

/// `Foundation.Locale.IdentifierType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.Locale.IdentifierType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LocaleIdentifierType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "icu"))]
    Icu,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bcp47"))]
    Bcp47,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cldr"))]
    Cldr,
}

/// `Foundation.Locale.Language`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Locale.Language")
)]
pub struct LocaleLanguage {
    pub(crate) absent: Absent,
}

impl Clone for LocaleLanguage {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LocaleLanguage {
    /// `Foundation.Locale.Language.init(components:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(components:)"))]
    pub fn with_components(
        platform: Platform,
        components: &LocaleLanguageComponents,
    ) -> LocaleLanguage {
        let _ = components;
        platform.never()
    }

    /// `Foundation.Locale.Language.init(languageCode:script:region:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(languageCode:script:region:)")
    )]
    pub fn with_language_code_script_region(
        platform: Platform,
        language_code: Option<&LocaleLanguageCode>,
        script: Option<&LocaleScript>,
        region: Option<&LocaleRegion>,
    ) -> LocaleLanguage {
        let _ = (language_code, script, region);
        platform.never()
    }

    /// `Foundation.Locale.Language.systemLanguages`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemLanguages"))]
    pub fn system_languages(platform: Platform) -> Vec<LocaleLanguage> {
        platform.never()
    }

    /// `Foundation.Locale.Language.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Locale.Language.lineLayoutDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineLayoutDirection"))]
    pub fn line_layout_direction(&self) -> NsLocaleLanguageDirection {
        match self.absent {}
    }

    /// `Foundation.Locale.Language.characterDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "characterDirection"))]
    pub fn character_direction(&self) -> NsLocaleLanguageDirection {
        match self.absent {}
    }

    /// `Foundation.Locale.Language.parent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parent"))]
    pub fn parent(&self) -> Option<LocaleLanguage> {
        match self.absent {}
    }

    /// `Foundation.Locale.Language.hasCommonParent(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hasCommonParent(with:)"))]
    pub fn has_common_parent(&self, language: &LocaleLanguage) -> bool {
        let _ = language;
        match self.absent {}
    }

    /// `Foundation.Locale.Language.isEquivalent(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEquivalent(to:)"))]
    pub fn is_equivalent(&self, language: &LocaleLanguage) -> bool {
        let _ = language;
        match self.absent {}
    }

    /// `Foundation.Locale.Language.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(platform: Platform, identifier: &str) -> LocaleLanguage {
        let _ = identifier;
        platform.never()
    }
}

impl LocaleLanguage {
    /// `Foundation.Locale.Language.minimalIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimalIdentifier"))]
    pub fn minimal_identifier(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Locale.Language.maximalIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximalIdentifier"))]
    pub fn maximal_identifier(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Locale.Language.languageCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "languageCode"))]
    pub fn language_code(&self) -> Option<LocaleLanguageCode> {
        match self.absent {}
    }

    /// `Foundation.Locale.Language.script`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "script"))]
    pub fn script(&self) -> Option<LocaleScript> {
        match self.absent {}
    }

    /// `Foundation.Locale.Language.region`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "region"))]
    pub fn region(&self) -> Option<LocaleRegion> {
        match self.absent {}
    }
}
