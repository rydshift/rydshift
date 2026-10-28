// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLocale {
    /// `Foundation.NSLocale.autoupdatingCurrent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "autoupdatingCurrent")
    )]
    pub fn autoupdating_current(platform: Platform) -> Locale {
        platform.never()
    }

    /// `Foundation.NSLocale.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> Locale {
        platform.never()
    }

    /// `Foundation.NSLocale.system`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "system"))]
    pub fn system(platform: Platform) -> Locale {
        platform.never()
    }

    /// `Foundation.NSLocale.availableLocaleIdentifiers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "availableLocaleIdentifiers")
    )]
    pub fn available_locale_identifiers(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `Foundation.NSLocale.isoLanguageCodes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isoLanguageCodes"))]
    pub fn iso_language_codes(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `Foundation.NSLocale.isoCountryCodes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isoCountryCodes"))]
    pub fn iso_country_codes(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `Foundation.NSLocale.isoCurrencyCodes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isoCurrencyCodes"))]
    pub fn iso_currency_codes(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `Foundation.NSLocale.commonISOCurrencyCodes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "commonISOCurrencyCodes")
    )]
    pub fn common_iso_currency_codes(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `Foundation.NSLocale.preferredLanguages`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "preferredLanguages"))]
    pub fn preferred_languages(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `Foundation.NSLocale.canonicalLocaleIdentifier(from:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "canonicalLocaleIdentifier(from:)")
    )]
    pub fn canonical_locale_identifier(platform: Platform, string: &str) -> String {
        let _ = string;
        platform.never()
    }
}

impl NsLocale {
    /// `Foundation.NSLocale.canonicalLanguageIdentifier(from:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "canonicalLanguageIdentifier(from:)")
    )]
    pub fn canonical_language_identifier(platform: Platform, string: &str) -> String {
        let _ = string;
        platform.never()
    }

    /// `Foundation.NSLocale.localeIdentifier(fromWindowsLocaleCode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "localeIdentifier(fromWindowsLocaleCode:)")
    )]
    pub fn locale_identifier_from_windows_locale_code(
        platform: Platform,
        lcid: u32,
    ) -> Option<String> {
        let _ = lcid;
        platform.never()
    }

    /// `Foundation.NSLocale.windowsLocaleCode(fromLocaleIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "windowsLocaleCode(fromLocaleIdentifier:)")
    )]
    pub fn windows_locale_code(platform: Platform, locale_identifier: &str) -> u32 {
        let _ = locale_identifier;
        platform.never()
    }

    /// `Foundation.NSLocale.characterDirection(forLanguage:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "characterDirection(forLanguage:)")
    )]
    pub fn character_direction(
        platform: Platform,
        iso_lang_code: &str,
    ) -> NsLocaleLanguageDirection {
        let _ = iso_lang_code;
        platform.never()
    }

    /// `Foundation.NSLocale.lineDirection(forLanguage:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "lineDirection(forLanguage:)")
    )]
    pub fn line_direction(platform: Platform, iso_lang_code: &str) -> NsLocaleLanguageDirection {
        let _ = iso_lang_code;
        platform.never()
    }

    /// `Foundation.NSLocale.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsLocale {
        platform.never()
    }
}

/// `Foundation.NSLocale.LanguageDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSLocale.LanguageDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLocaleLanguageDirection(pub usize);

impl NsLocaleLanguageDirection {
    /// `Foundation.NSLocale.LanguageDirection.unknown`.
    pub const UNKNOWN: NsLocaleLanguageDirection = NsLocaleLanguageDirection(0);

    /// `Foundation.NSLocale.LanguageDirection.leftToRight`.
    pub const LEFT_TO_RIGHT: NsLocaleLanguageDirection = NsLocaleLanguageDirection(1);

    /// `Foundation.NSLocale.LanguageDirection.rightToLeft`.
    pub const RIGHT_TO_LEFT: NsLocaleLanguageDirection = NsLocaleLanguageDirection(2);

    /// `Foundation.NSLocale.LanguageDirection.topToBottom`.
    pub const TOP_TO_BOTTOM: NsLocaleLanguageDirection = NsLocaleLanguageDirection(3);

    /// `Foundation.NSLocale.LanguageDirection.bottomToTop`.
    pub const BOTTOM_TO_TOP: NsLocaleLanguageDirection = NsLocaleLanguageDirection(4);
}

/// `Foundation.NSLock`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSLock"))]
pub struct NsLock {
    absent: Absent,
}

impl Clone for NsLock {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsLock {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSLock`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsLock> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsLock) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsLock {
    /// `Foundation.NSLock.try()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "try()"))]
    pub fn try_(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSLock.lock(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lock(before:)"))]
    pub fn lock(&self, limit: &Date) -> bool {
        let _ = limit;
        match self.absent {}
    }

    /// `Foundation.NSLock.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSLock.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSLock.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsLock {
        platform.never()
    }
}
