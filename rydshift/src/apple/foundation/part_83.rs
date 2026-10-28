// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl LocaleComponents {
    /// `Foundation.Locale.Components.variant`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "variant"))]
    pub fn variant(&self) -> Option<LocaleVariant> {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Components.variant`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "variant", set))]
    pub fn set_variant(&mut self, value: Option<&LocaleVariant>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Components.init(languageCode:script:languageRegion:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(languageCode:script:languageRegion:)")
    )]
    pub fn with_language_code_script_language_region(
        platform: Platform,
        language_code: Option<&LocaleLanguageCode>,
        script: Option<&LocaleScript>,
        language_region: Option<&LocaleRegion>,
    ) -> LocaleComponents {
        let _ = (language_code, script, language_region);
        platform.never()
    }

    /// `Foundation.Locale.Components.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Locale.Components.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(platform: Platform, identifier: &str) -> LocaleComponents {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.Locale.Components.init(locale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(locale:)"))]
    pub fn with_locale(platform: Platform, locale: &Locale) -> LocaleComponents {
        let _ = locale;
        platform.never()
    }
}

/// `Foundation.Locale.Currency`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Locale.Currency")
)]
pub struct LocaleCurrency {
    pub(crate) absent: Absent,
}

impl Clone for LocaleCurrency {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
