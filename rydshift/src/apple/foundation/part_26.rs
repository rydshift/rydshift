// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl Locale {
    /// `Foundation.Locale.canonicalLanguageIdentifier(from:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "canonicalLanguageIdentifier(from:)")
    )]
    pub fn canonical_language_identifier(platform: Platform, string: &str) -> String {
        let _ = string;
        platform.never()
    }

    /// `Foundation.Locale.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Locale.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Locale.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Locale.identifier(fromWindowsLocaleCode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "identifier(fromWindowsLocaleCode:)")
    )]
    pub fn identifier_from_windows_locale_code(platform: Platform, code: isize) -> Option<String> {
        let _ = code;
        platform.never()
    }

    /// `Foundation.Locale.windowsLocaleCode(fromIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "windowsLocaleCode(fromIdentifier:)")
    )]
    pub fn windows_locale_code(platform: Platform, identifier: &str) -> Option<isize> {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.Locale.identifier(_:from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "identifier(_:from:)"))]
    pub fn identifier_from(
        platform: Platform,
        type_: LocaleIdentifierType,
        string: &str,
    ) -> String {
        let _ = (type_, string);
        platform.never()
    }

    /// `Foundation.Locale.availableIdentifiers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "availableIdentifiers")
    )]
    pub fn available_identifiers(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `Foundation.Locale.commonISOCurrencyCodes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "commonISOCurrencyCodes")
    )]
    pub fn common_iso_currency_codes(platform: Platform) -> Vec<String> {
        platform.never()
    }
}

/// `Foundation.Locale.Collation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Locale.Collation")
)]
pub struct LocaleCollation {
    pub(crate) absent: Absent,
}

impl Clone for LocaleCollation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
