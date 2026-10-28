// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDecimalNumber {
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

    /// `Foundation.NSDecimalNumber.init(floatLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(floatLiteral:)"))]
    pub fn with_float_literal(platform: Platform, value: f64) -> NsDecimalNumber {
        let _ = value;
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init(booleanLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(booleanLiteral:)"))]
    pub fn with_boolean_literal(platform: Platform, value: bool) -> NsDecimalNumber {
        let _ = value;
        platform.never()
    }
}

impl NsDecimalNumber {
    /// `Foundation.NSDecimalNumber.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsDecimalNumber> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init(range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(range:)"))]
    pub fn with_range(platform: Platform, range: NsRange) -> NsDecimalNumber {
        let _ = range;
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

    /// `Foundation.NSDecimalNumber.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDecimalNumber {
        platform.never()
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

/// `Foundation.NSDecimalNumberHandler`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSDecimalNumberHandler")
)]
pub struct NsDecimalNumberHandler {
    absent: Absent,
}

impl Clone for NsDecimalNumberHandler {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDecimalNumberHandler {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSDecimalNumberHandler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDecimalNumberHandler> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDecimalNumberHandler) -> bool {
        let _ = other;
        match self.absent {}
    }
}
