// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDateInterval {
    /// `Foundation.NSDateInterval.startDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startDate"))]
    pub fn start_date(&self) -> Date {
        match self.absent {}
    }

    /// `Foundation.NSDateInterval.endDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endDate"))]
    pub fn end_date(&self) -> Date {
        match self.absent {}
    }

    /// `Foundation.NSDateInterval.duration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.NSDateInterval.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDateInterval {
        platform.never()
    }

    /// `Foundation.NSDateInterval.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> NsDateInterval {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSDateInterval.init(start:duration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(start:duration:)"))]
    pub fn with_start_duration(
        platform: Platform,
        start_date: &Date,
        duration: f64,
    ) -> NsDateInterval {
        let _ = (start_date, duration);
        platform.never()
    }

    /// `Foundation.NSDateInterval.init(start:end:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(start:end:)"))]
    pub fn with_start_end(
        platform: Platform,
        start_date: &Date,
        end_date: &Date,
    ) -> NsDateInterval {
        let _ = (start_date, end_date);
        platform.never()
    }

    /// `Foundation.NSDateInterval.compare(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:)"))]
    pub fn compare(&self, date_interval: &DateInterval) -> ComparisonResult {
        let _ = date_interval;
        match self.absent {}
    }

    /// `Foundation.NSDateInterval.isEqual(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(to:)"))]
    pub fn is_equal(&self, date_interval: &DateInterval) -> bool {
        let _ = date_interval;
        match self.absent {}
    }

    /// `Foundation.NSDateInterval.intersects(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersects(_:)"))]
    pub fn intersects(&self, date_interval: &DateInterval) -> bool {
        let _ = date_interval;
        match self.absent {}
    }
}

impl NsDateInterval {
    /// `Foundation.NSDateInterval.intersection(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersection(with:)"))]
    pub fn intersection(&self, date_interval: &DateInterval) -> Option<DateInterval> {
        let _ = date_interval;
        match self.absent {}
    }

    /// `Foundation.NSDateInterval.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, date: &Date) -> bool {
        let _ = date;
        match self.absent {}
    }
}

/// `Foundation.NSDecimalNumber`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSDecimalNumber"))]
pub struct NsDecimalNumber {
    pub(crate) absent: Absent,
}

impl Clone for NsDecimalNumber {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDecimalNumber {
    /// The value as a `Foundation.NSNumber`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_number(&self) -> NsNumber {
        match self.absent {}
    }

    /// The value as a `Foundation.NSValue`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_value(&self) -> NsValue {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSDecimalNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDecimalNumber> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDecimalNumber) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDecimalNumber {
    /// `Foundation.NSDecimalNumber.init(mantissa:exponent:isNegative:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(mantissa:exponent:isNegative:)")
    )]
    pub fn with_mantissa_exponent_is_negative(
        platform: Platform,
        mantissa: u64,
        exponent: i16,
        flag: bool,
    ) -> NsDecimalNumber {
        let _ = (mantissa, exponent, flag);
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init(decimal:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(decimal:)"))]
    pub fn with_decimal(platform: Platform, dcm: &Decimal) -> NsDecimalNumber {
        let _ = dcm;
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(platform: Platform, number_value: Option<&str>) -> NsDecimalNumber {
        let _ = number_value;
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init(string:locale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:locale:)"))]
    pub fn with_string_locale(
        platform: Platform,
        number_value: Option<&str>,
        locale: Option<&NsObject>,
    ) -> NsDecimalNumber {
        let _ = (number_value, locale);
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.description(withLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "description(withLocale:)"))]
    pub fn description(&self, locale: Option<&NsObject>) -> String {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.decimalValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "decimalValue"))]
    pub fn decimal_value(&self) -> Decimal {
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.zero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zero"))]
    pub fn zero(platform: Platform) -> NsDecimalNumber {
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.one`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "one"))]
    pub fn one(platform: Platform) -> NsDecimalNumber {
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.minimum`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "minimum"))]
    pub fn minimum(platform: Platform) -> NsDecimalNumber {
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.maximum`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "maximum"))]
    pub fn maximum(platform: Platform) -> NsDecimalNumber {
        platform.never()
    }
}
