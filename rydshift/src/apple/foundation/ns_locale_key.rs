// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsLocaleKey {
    /// `Foundation.NSLocale.Key.measurementSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "measurementSystem"))]
    pub fn measurement_system(platform: Platform) -> NsLocaleKey {
        platform.never()
    }

    /// `Foundation.NSLocale.Key.decimalSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "decimalSeparator"))]
    pub fn decimal_separator(platform: Platform) -> NsLocaleKey {
        platform.never()
    }

    /// `Foundation.NSLocale.Key.groupingSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "groupingSeparator"))]
    pub fn grouping_separator(platform: Platform) -> NsLocaleKey {
        platform.never()
    }

    /// `Foundation.NSLocale.Key.currencySymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "currencySymbol"))]
    pub fn currency_symbol(platform: Platform) -> NsLocaleKey {
        platform.never()
    }

    /// `Foundation.NSLocale.Key.currencyCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "currencyCode"))]
    pub fn currency_code(platform: Platform) -> NsLocaleKey {
        platform.never()
    }

    /// `Foundation.NSLocale.Key.collatorIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "collatorIdentifier"))]
    pub fn collator_identifier(platform: Platform) -> NsLocaleKey {
        platform.never()
    }

    /// `Foundation.NSLocale.Key.quotationBeginDelimiterKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "quotationBeginDelimiterKey")
    )]
    pub fn quotation_begin_delimiter_key(platform: Platform) -> NsLocaleKey {
        platform.never()
    }

    /// `Foundation.NSLocale.Key.quotationEndDelimiterKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "quotationEndDelimiterKey")
    )]
    pub fn quotation_end_delimiter_key(platform: Platform) -> NsLocaleKey {
        platform.never()
    }

    /// `Foundation.NSLocale.Key.alternateQuotationBeginDelimiterKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alternateQuotationBeginDelimiterKey")
    )]
    pub fn alternate_quotation_begin_delimiter_key(platform: Platform) -> NsLocaleKey {
        platform.never()
    }

    /// `Foundation.NSLocale.Key.alternateQuotationEndDelimiterKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alternateQuotationEndDelimiterKey")
    )]
    pub fn alternate_quotation_end_delimiter_key(platform: Platform) -> NsLocaleKey {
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
    pub(crate) absent: Absent,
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
