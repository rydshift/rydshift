// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLocale {
    /// `Foundation.NSLocale.init(localeIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(localeIdentifier:)"))]
    pub fn with_locale_identifier(platform: Platform, string: &str) -> NsLocale {
        let _ = string;
        platform.never()
    }

    /// `Foundation.NSLocale.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsLocale> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSLocale.localeIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localeIdentifier"))]
    pub fn locale_identifier(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSLocale.localizedString(forLocaleIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forLocaleIdentifier:)")
    )]
    pub fn localized_string_for_locale_identifier(&self, locale_identifier: &str) -> String {
        let _ = locale_identifier;
        match self.absent {}
    }

    /// `Foundation.NSLocale.languageCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "languageCode"))]
    pub fn language_code(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSLocale.localizedString(forLanguageCode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forLanguageCode:)")
    )]
    pub fn localized_string_for_language_code(&self, language_code: &str) -> Option<String> {
        let _ = language_code;
        match self.absent {}
    }

    /// `Foundation.NSLocale.languageIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "languageIdentifier"))]
    pub fn language_identifier(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSLocale.localizedString(forCountryCode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forCountryCode:)")
    )]
    pub fn localized_string_for_country_code(&self, country_code: &str) -> Option<String> {
        let _ = country_code;
        match self.absent {}
    }

    /// `Foundation.NSLocale.regionCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "regionCode"))]
    pub fn region_code(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSLocale.scriptCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scriptCode"))]
    pub fn script_code(&self) -> Option<String> {
        match self.absent {}
    }
}

impl NsLocale {
    /// `Foundation.NSLocale.localizedString(forScriptCode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forScriptCode:)")
    )]
    pub fn localized_string_for_script_code(&self, script_code: &str) -> Option<String> {
        let _ = script_code;
        match self.absent {}
    }

    /// `Foundation.NSLocale.variantCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "variantCode"))]
    pub fn variant_code(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSLocale.localizedString(forVariantCode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forVariantCode:)")
    )]
    pub fn localized_string_for_variant_code(&self, variant_code: &str) -> Option<String> {
        let _ = variant_code;
        match self.absent {}
    }

    /// `Foundation.NSLocale.exemplarCharacterSet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "exemplarCharacterSet"))]
    pub fn exemplar_character_set(&self) -> CharacterSet {
        match self.absent {}
    }

    /// `Foundation.NSLocale.calendarIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendarIdentifier"))]
    pub fn calendar_identifier(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSLocale.localizedString(forCalendarIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forCalendarIdentifier:)")
    )]
    pub fn localized_string_for_calendar_identifier(
        &self,
        calendar_identifier: &str,
    ) -> Option<String> {
        let _ = calendar_identifier;
        match self.absent {}
    }

    /// `Foundation.NSLocale.collationIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collationIdentifier"))]
    pub fn collation_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSLocale.localizedString(forCollationIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forCollationIdentifier:)")
    )]
    pub fn localized_string_for_collation_identifier(
        &self,
        collation_identifier: &str,
    ) -> Option<String> {
        let _ = collation_identifier;
        match self.absent {}
    }

    /// `Foundation.NSLocale.usesMetricSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesMetricSystem"))]
    pub fn uses_metric_system(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSLocale.decimalSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "decimalSeparator"))]
    pub fn decimal_separator(&self) -> String {
        match self.absent {}
    }
}

impl NsLocale {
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

    /// `Foundation.NSLocale.alternateQuotationEndDelimiter`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "alternateQuotationEndDelimiter")
    )]
    pub fn alternate_quotation_end_delimiter(&self) -> String {
        match self.absent {}
    }
}
