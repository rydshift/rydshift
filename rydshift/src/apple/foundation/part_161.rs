// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLocale {
    /// `Foundation.NSLocale.decimalSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "decimalSeparator"))]
    pub fn decimal_separator(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSLocale.groupingSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupingSeparator"))]
    pub fn grouping_separator(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSLocale.currencySymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currencySymbol"))]
    pub fn currency_symbol(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSLocale.currencyCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currencyCode"))]
    pub fn currency_code(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSLocale.localizedString(forCurrencyCode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forCurrencyCode:)")
    )]
    pub fn localized_string_for_currency_code(&self, currency_code: &str) -> Option<String> {
        let _ = currency_code;
        match self.absent {}
    }

    /// `Foundation.NSLocale.collatorIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collatorIdentifier"))]
    pub fn collator_identifier(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSLocale.localizedString(forCollatorIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forCollatorIdentifier:)")
    )]
    pub fn localized_string_for_collator_identifier(
        &self,
        collator_identifier: &str,
    ) -> Option<String> {
        let _ = collator_identifier;
        match self.absent {}
    }

    /// `Foundation.NSLocale.quotationBeginDelimiter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "quotationBeginDelimiter"))]
    pub fn quotation_begin_delimiter(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSLocale.quotationEndDelimiter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "quotationEndDelimiter"))]
    pub fn quotation_end_delimiter(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSLocale.alternateQuotationBeginDelimiter`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "alternateQuotationBeginDelimiter")
    )]
    pub fn alternate_quotation_begin_delimiter(&self) -> String {
        match self.absent {}
    }
}

impl NsLocale {
    /// `Foundation.NSLocale.alternateQuotationEndDelimiter`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "alternateQuotationEndDelimiter")
    )]
    pub fn alternate_quotation_end_delimiter(&self) -> String {
        match self.absent {}
    }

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
}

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
