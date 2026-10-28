// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsDecimalNumber {
    /// `Foundation.NSDecimalNumber.notANumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "notANumber"))]
    pub fn not_a_number(platform: Platform) -> NsDecimalNumber {
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.adding(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "adding(_:)"))]
    pub fn adding(&self, decimal_number: &NsDecimalNumber) -> NsDecimalNumber {
        let _ = decimal_number;
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.subtracting(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "subtracting(_:)"))]
    pub fn subtracting(&self, decimal_number: &NsDecimalNumber) -> NsDecimalNumber {
        let _ = decimal_number;
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.multiplying(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "multiplying(by:)"))]
    pub fn multiplying_by(&self, decimal_number: &NsDecimalNumber) -> NsDecimalNumber {
        let _ = decimal_number;
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.dividing(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dividing(by:)"))]
    pub fn dividing(&self, decimal_number: &NsDecimalNumber) -> NsDecimalNumber {
        let _ = decimal_number;
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.raising(toPower:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "raising(toPower:)"))]
    pub fn raising(&self, power: isize) -> NsDecimalNumber {
        let _ = power;
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.multiplying(byPowerOf10:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "multiplying(byPowerOf10:)"))]
    pub fn multiplying_by_power_of10(&self, power: i16) -> NsDecimalNumber {
        let _ = power;
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.compare(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:)"))]
    pub fn compare(&self, decimal_number: &NsNumber) -> ComparisonResult {
        let _ = decimal_number;
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.doubleValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "doubleValue"))]
    pub fn double_value(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.init(integerLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(integerLiteral:)"))]
    pub fn with_integer_literal(platform: Platform, value: isize) -> NsDecimalNumber {
        let _ = value;
        platform.never()
    }
}
