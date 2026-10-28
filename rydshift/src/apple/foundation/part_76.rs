// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl Locale {
    /// `Foundation.Locale.language`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "language"))]
    pub fn language(&self) -> LocaleLanguage {
        match self.absent {}
    }

    /// `Foundation.Locale.identifier(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "identifier(_:)"))]
    pub fn identifier_locale_identifier_type(&self, type_: LocaleIdentifierType) -> String {
        let _ = type_;
        match self.absent {}
    }

    /// `Foundation.Locale.hourCycle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hourCycle"))]
    pub fn hour_cycle(&self) -> LocaleHourCycle {
        match self.absent {}
    }

    /// `Foundation.Locale.collation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collation"))]
    pub fn collation(&self) -> LocaleCollation {
        match self.absent {}
    }

    /// `Foundation.Locale.region`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "region"))]
    pub fn region(&self) -> Option<LocaleRegion> {
        match self.absent {}
    }

    /// `Foundation.Locale.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> Option<TimeZone> {
        match self.absent {}
    }

    /// `Foundation.Locale.subdivision`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subdivision"))]
    pub fn subdivision(&self) -> Option<LocaleSubdivision> {
        match self.absent {}
    }

    /// `Foundation.Locale.variant`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "variant"))]
    pub fn variant(&self) -> Option<LocaleVariant> {
        match self.absent {}
    }

    /// `Foundation.Locale.preferredLanguages`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "preferredLanguages"))]
    pub fn preferred_languages(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `Foundation.Locale.preferredLocales`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "preferredLocales",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn preferred_locales(platform: Platform, since: Since26_0) -> Vec<Locale> {
        let _ = since;
        platform.never()
    }
}
