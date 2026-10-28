// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDecimalNumber {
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

    /// `Foundation.NSDecimalNumber.init(nonretainedObject:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nonretainedObject:)"))]
    pub fn with_nonretained_object(
        platform: Platform,
        an_object: Option<&NsObject>,
    ) -> NsDecimalNumber {
        let _ = an_object;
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
    pub(crate) absent: Absent,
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

impl NsDecimalNumberHandler {
    /// `Foundation.NSDecimalNumberHandler.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> NsDecimalNumberHandler {
        platform.never()
    }

    /// `Foundation.NSDecimalNumberHandler.init(roundingMode:scale:raiseOnExactness:raiseOnOverflow:raiseOnUnderflow:raiseOnDivideByZero:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(roundingMode:scale:raiseOnExactness:raiseOnOverflow:raiseOnUnderflow:raiseOnDivideByZero:)"
        )
    )]
    pub fn with_rounding_mode_scale_raise_on_exactness_raise_on_overflow_raise_on_underflow_raise_on_divide_by_zero(
        platform: Platform,
        rounding_mode: NsDecimalNumberRoundingMode,
        scale: i16,
        exact: bool,
        overflow: bool,
        underflow: bool,
        divide_by_zero: bool,
    ) -> NsDecimalNumberHandler {
        let _ = (
            rounding_mode,
            scale,
            exact,
            overflow,
            underflow,
            divide_by_zero,
        );
        platform.never()
    }

    /// `Foundation.NSDecimalNumberHandler.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsDecimalNumberHandler> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSDecimalNumberHandler.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDecimalNumberHandler {
        platform.never()
    }

    /// `Foundation.NSDecimalNumberHandler.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumberHandler.roundingMode()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "roundingMode()"))]
    pub fn rounding_mode(&self) -> NsDecimalNumberRoundingMode {
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumberHandler.scale()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scale()"))]
    pub fn scale(&self) -> i16 {
        match self.absent {}
    }
}
