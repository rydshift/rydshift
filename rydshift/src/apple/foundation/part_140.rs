// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDecimalNumber {
    /// `Foundation.NSDecimalNumber.raising(toPower:withBehavior:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "raising(toPower:withBehavior:)")
    )]
    pub fn raising_to_power_with_behavior(
        &self,
        power: isize,
        behavior: Option<&AnyNsDecimalNumberBehaviors>,
    ) -> NsDecimalNumber {
        let _ = (power, behavior);
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.multiplying(byPowerOf10:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "multiplying(byPowerOf10:)"))]
    pub fn multiplying_by_power_of10(&self, power: i16) -> NsDecimalNumber {
        let _ = power;
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.multiplying(byPowerOf10:withBehavior:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "multiplying(byPowerOf10:withBehavior:)")
    )]
    pub fn multiplying_by_power_of10_with_behavior(
        &self,
        power: i16,
        behavior: Option<&AnyNsDecimalNumberBehaviors>,
    ) -> NsDecimalNumber {
        let _ = (power, behavior);
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.rounding(accordingToBehavior:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rounding(accordingToBehavior:)")
    )]
    pub fn rounding(&self, behavior: Option<&AnyNsDecimalNumberBehaviors>) -> NsDecimalNumber {
        let _ = behavior;
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.compare(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:)"))]
    pub fn compare(&self, decimal_number: &NsNumber) -> ComparisonResult {
        let _ = decimal_number;
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumber.defaultBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultBehavior"))]
    pub fn default_behavior(platform: Platform) -> AnyNsDecimalNumberBehaviors {
        platform.never()
    }

    /// Sets `Foundation.NSDecimalNumber.defaultBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultBehavior", set)
    )]
    pub fn set_default_behavior(platform: Platform, value: &AnyNsDecimalNumberBehaviors) {
        let _ = value;
        platform.never()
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

    /// `Foundation.NSDecimalNumber.init(floatLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(floatLiteral:)"))]
    pub fn with_float_literal(platform: Platform, value: f64) -> NsDecimalNumber {
        let _ = value;
        platform.never()
    }
}

impl NsDecimalNumber {
    /// `Foundation.NSDecimalNumber.init(booleanLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(booleanLiteral:)"))]
    pub fn with_boolean_literal(platform: Platform, value: bool) -> NsDecimalNumber {
        let _ = value;
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsDecimalNumber> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init(point:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(point:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_point(platform: Platform, point: CgPoint) -> NsDecimalNumber {
        let _ = point;
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init(size:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(size:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_size(platform: Platform, size: CgSize) -> NsDecimalNumber {
        let _ = size;
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init(rect:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rect:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_rect(platform: Platform, rect: CgRect) -> NsDecimalNumber {
        let _ = rect;
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init(edgeInsets:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(edgeInsets:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_edge_insets(platform: Platform, insets: NsEdgeInsets) -> NsDecimalNumber {
        let _ = insets;
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init(range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(range:)"))]
    pub fn with_range(platform: Platform, range: NsRange) -> NsDecimalNumber {
        let _ = range;
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init(nonretainedObject:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nonretainedObject:)"))]
    pub fn with_nonretained_object(
        platform: Platform,
        an_object: Option<&NsObject>,
    ) -> NsDecimalNumber {
        let _ = an_object;
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDecimalNumber {
        platform.never()
    }
}

/// `any Foundation.NSDecimalNumberBehaviors`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.NSDecimalNumberBehaviors")
)]
pub struct AnyNsDecimalNumberBehaviors {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsDecimalNumberBehaviors {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsDecimalNumberBehaviors {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsDecimalNumberBehaviors) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `Foundation.NSDecimalNumber.CalculationError`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSDecimalNumber.CalculationError")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDecimalNumberCalculationError(pub usize);

impl NsDecimalNumberCalculationError {
    /// `Foundation.NSDecimalNumber.CalculationError.noError`.
    pub const NO_ERROR: NsDecimalNumberCalculationError = NsDecimalNumberCalculationError(0);

    /// `Foundation.NSDecimalNumber.CalculationError.lossOfPrecision`.
    pub const LOSS_OF_PRECISION: NsDecimalNumberCalculationError =
        NsDecimalNumberCalculationError(1);

    /// `Foundation.NSDecimalNumber.CalculationError.underflow`.
    pub const UNDERFLOW: NsDecimalNumberCalculationError = NsDecimalNumberCalculationError(2);

    /// `Foundation.NSDecimalNumber.CalculationError.overflow`.
    pub const OVERFLOW: NsDecimalNumberCalculationError = NsDecimalNumberCalculationError(3);

    /// `Foundation.NSDecimalNumber.CalculationError.divideByZero`.
    pub const DIVIDE_BY_ZERO: NsDecimalNumberCalculationError = NsDecimalNumberCalculationError(4);
}
