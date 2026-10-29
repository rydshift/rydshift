// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsLock {
    /// `Foundation.NSLock.try()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "try()"))]
    pub fn try_(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSLock.lock(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lock(before:)"))]
    pub fn lock_before(&self, limit: &Date) -> bool {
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

    /// `Foundation.NSLock.lock()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lock()"))]
    pub fn lock(&self) {
        match self.absent {}
    }

    /// `Foundation.NSLock.unlock()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unlock()"))]
    pub fn unlock(&self) {
        match self.absent {}
    }
}

/// `any Foundation.NSLocking`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "Foundation.NSLocking"))]
pub struct AnyNsLocking {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsLocking {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsLocking {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsLocking) -> bool {
        let _ = other;
        match self.absent {}
    }
}
