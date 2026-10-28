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

    /// `Foundation.NSDecimalNumber.adding(_:withBehavior:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "adding(_:withBehavior:)"))]
    pub fn adding_with_behavior(
        &self,
        decimal_number: &NsDecimalNumber,
        behavior: Option<&AnyNsDecimalNumberBehaviors>,
    ) -> NsDecimalNumber {
        let _ = (decimal_number, behavior);
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.subtracting(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "subtracting(_:)"))]
    pub fn subtracting(&self, decimal_number: &NsDecimalNumber) -> NsDecimalNumber {
        let _ = decimal_number;
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.subtracting(_:withBehavior:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "subtracting(_:withBehavior:)")
    )]
    pub fn subtracting_with_behavior(
        &self,
        decimal_number: &NsDecimalNumber,
        behavior: Option<&AnyNsDecimalNumberBehaviors>,
    ) -> NsDecimalNumber {
        let _ = (decimal_number, behavior);
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.multiplying(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "multiplying(by:)"))]
    pub fn multiplying_by(&self, decimal_number: &NsDecimalNumber) -> NsDecimalNumber {
        let _ = decimal_number;
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.multiplying(by:withBehavior:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "multiplying(by:withBehavior:)")
    )]
    pub fn multiplying_by_with_behavior(
        &self,
        decimal_number: &NsDecimalNumber,
        behavior: Option<&AnyNsDecimalNumberBehaviors>,
    ) -> NsDecimalNumber {
        let _ = (decimal_number, behavior);
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.dividing(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dividing(by:)"))]
    pub fn dividing_by(&self, decimal_number: &NsDecimalNumber) -> NsDecimalNumber {
        let _ = decimal_number;
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.dividing(by:withBehavior:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dividing(by:withBehavior:)"))]
    pub fn dividing_by_with_behavior(
        &self,
        decimal_number: &NsDecimalNumber,
        behavior: Option<&AnyNsDecimalNumberBehaviors>,
    ) -> NsDecimalNumber {
        let _ = (decimal_number, behavior);
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.raising(toPower:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "raising(toPower:)"))]
    pub fn raising_to_power(&self, power: isize) -> NsDecimalNumber {
        let _ = power;
        match self.absent {}
    }
}
