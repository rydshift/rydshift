// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLocale {
    /// `Foundation.NSLocale.canonicalLocaleIdentifier(from:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "canonicalLocaleIdentifier(from:)")
    )]
    pub fn canonical_locale_identifier(platform: Platform, string: &str) -> String {
        let _ = string;
        platform.never()
    }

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

    /// `Foundation.NSLocale.currentLocaleDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "currentLocaleDidChangeNotification")
    )]
    pub fn current_locale_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSLocale.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsLocale {
        platform.never()
    }

    /// `Foundation.NSLocale.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSLocale.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSLocale.Key`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.NSLocale.Key"))]
pub struct NsLocaleKey {
    pub(crate) absent: Absent,
}

impl Clone for NsLocaleKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsLocaleKey {
    /// `Foundation.NSLocale.Key.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsLocaleKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSLocale.Key.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identifier"))]
    pub fn identifier(platform: Platform) -> NsLocaleKey {
        platform.never()
    }

    /// `Foundation.NSLocale.Key.languageCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "languageCode"))]
    pub fn language_code(platform: Platform) -> NsLocaleKey {
        platform.never()
    }

    /// `Foundation.NSLocale.Key.countryCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "countryCode"))]
    pub fn country_code(platform: Platform) -> NsLocaleKey {
        platform.never()
    }

    /// `Foundation.NSLocale.Key.scriptCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "scriptCode"))]
    pub fn script_code(platform: Platform) -> NsLocaleKey {
        platform.never()
    }

    /// `Foundation.NSLocale.Key.variantCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "variantCode"))]
    pub fn variant_code(platform: Platform) -> NsLocaleKey {
        platform.never()
    }

    /// `Foundation.NSLocale.Key.exemplarCharacterSet`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "exemplarCharacterSet")
    )]
    pub fn exemplar_character_set(platform: Platform) -> NsLocaleKey {
        platform.never()
    }

    /// `Foundation.NSLocale.Key.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "calendar"))]
    pub fn calendar(platform: Platform) -> NsLocaleKey {
        platform.never()
    }

    /// `Foundation.NSLocale.Key.collationIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "collationIdentifier")
    )]
    pub fn collation_identifier(platform: Platform) -> NsLocaleKey {
        platform.never()
    }

    /// `Foundation.NSLocale.Key.usesMetricSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "usesMetricSystem"))]
    pub fn uses_metric_system(platform: Platform) -> NsLocaleKey {
        platform.never()
    }
}
