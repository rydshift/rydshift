// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Locale {
    /// `Foundation.Locale.autoupdatingCurrent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "autoupdatingCurrent")
    )]
    pub fn autoupdating_current(platform: Platform) -> Locale {
        platform.never()
    }

    /// `Foundation.Locale.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> Locale {
        platform.never()
    }

    /// `Foundation.Locale.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(platform: Platform, identifier: &str) -> Locale {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.Locale.init(components:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(components:)"))]
    pub fn with_components(platform: Platform, components: &LocaleComponents) -> Locale {
        let _ = components;
        platform.never()
    }

    /// `Foundation.Locale.init(languageComponents:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(languageComponents:)"))]
    pub fn with_language_components(
        platform: Platform,
        language_components: &LocaleLanguageComponents,
    ) -> Locale {
        let _ = language_components;
        platform.never()
    }

    /// `Foundation.Locale.init(languageCode:script:languageRegion:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(languageCode:script:languageRegion:)")
    )]
    pub fn with_language_code_script_language_region(
        platform: Platform,
        language_code: Option<&LocaleLanguageCode>,
        script: Option<&LocaleScript>,
        language_region: Option<&LocaleRegion>,
    ) -> Locale {
        let _ = (language_code, script, language_region);
        platform.never()
    }

    /// `Foundation.Locale.localizedString(forIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forIdentifier:)")
    )]
    pub fn localized_string_for_identifier(&self, identifier: &str) -> Option<String> {
        let _ = identifier;
        match self.absent {}
    }

    /// `Foundation.Locale.localizedString(forLanguageCode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forLanguageCode:)")
    )]
    pub fn localized_string_for_language_code(&self, language_code: &str) -> Option<String> {
        let _ = language_code;
        match self.absent {}
    }

    /// `Foundation.Locale.localizedString(forRegionCode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forRegionCode:)")
    )]
    pub fn localized_string_for_region_code(&self, region_code: &str) -> Option<String> {
        let _ = region_code;
        match self.absent {}
    }

    /// `Foundation.Locale.localizedString(forScriptCode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forScriptCode:)")
    )]
    pub fn localized_string_for_script_code(&self, script_code: &str) -> Option<String> {
        let _ = script_code;
        match self.absent {}
    }
}

impl Locale {
    /// `Foundation.Locale.localizedString(forVariantCode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forVariantCode:)")
    )]
    pub fn localized_string_for_variant_code(&self, variant_code: &str) -> Option<String> {
        let _ = variant_code;
        match self.absent {}
    }

    /// `Foundation.Locale.localizedString(forCurrencyCode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forCurrencyCode:)")
    )]
    pub fn localized_string_for_currency_code(&self, currency_code: &str) -> Option<String> {
        let _ = currency_code;
        match self.absent {}
    }

    /// `Foundation.Locale.localizedString(forCollationIdentifier:)`.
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

    /// `Foundation.Locale.localizedString(forCollatorIdentifier:)`.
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

    /// `Foundation.Locale.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Locale.exemplarCharacterSet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "exemplarCharacterSet"))]
    pub fn exemplar_character_set(&self) -> Option<CharacterSet> {
        match self.absent {}
    }

    /// `Foundation.Locale.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Calendar {
        match self.absent {}
    }

    /// `Foundation.Locale.decimalSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "decimalSeparator"))]
    pub fn decimal_separator(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.Locale.groupingSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupingSeparator"))]
    pub fn grouping_separator(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.Locale.currencySymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currencySymbol"))]
    pub fn currency_symbol(&self) -> Option<String> {
        match self.absent {}
    }
}

impl Locale {
    /// `Foundation.Locale.collatorIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collatorIdentifier"))]
    pub fn collator_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.Locale.quotationBeginDelimiter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "quotationBeginDelimiter"))]
    pub fn quotation_begin_delimiter(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.Locale.quotationEndDelimiter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "quotationEndDelimiter"))]
    pub fn quotation_end_delimiter(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.Locale.alternateQuotationBeginDelimiter`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "alternateQuotationBeginDelimiter")
    )]
    pub fn alternate_quotation_begin_delimiter(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.Locale.alternateQuotationEndDelimiter`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "alternateQuotationEndDelimiter")
    )]
    pub fn alternate_quotation_end_delimiter(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.Locale.measurementSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "measurementSystem"))]
    pub fn measurement_system(&self) -> LocaleMeasurementSystem {
        match self.absent {}
    }

    /// `Foundation.Locale.currency`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currency"))]
    pub fn currency(&self) -> Option<LocaleCurrency> {
        match self.absent {}
    }

    /// `Foundation.Locale.numberingSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberingSystem"))]
    pub fn numbering_system(&self) -> LocaleNumberingSystem {
        match self.absent {}
    }

    /// `Foundation.Locale.availableNumberingSystems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "availableNumberingSystems"))]
    pub fn available_numbering_systems(&self) -> Vec<LocaleNumberingSystem> {
        match self.absent {}
    }

    /// `Foundation.Locale.firstDayOfWeek`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstDayOfWeek"))]
    pub fn first_day_of_week(&self) -> LocaleWeekday {
        match self.absent {}
    }
}
