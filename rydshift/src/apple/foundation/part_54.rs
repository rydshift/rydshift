// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Decimal {
    /// `Foundation.Decimal.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_u8(platform: Platform, value: u8) -> Decimal {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Decimal.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_i8(platform: Platform, value: i8) -> Decimal {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Decimal.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_u16(platform: Platform, value: u16) -> Decimal {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Decimal.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_i16(platform: Platform, value: i16) -> Decimal {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Decimal.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_u32(platform: Platform, value: u32) -> Decimal {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Decimal.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_i32(platform: Platform, value: i32) -> Decimal {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Decimal.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_u64(platform: Platform, value: u64) -> Decimal {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Decimal.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_i64(platform: Platform, value: i64) -> Decimal {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Decimal.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_isize(platform: Platform, value: isize) -> Decimal {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Decimal.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_f64(platform: Platform, value: f64) -> Decimal {
        let _ = value;
        platform.never()
    }
}

impl Decimal {
    /// `Foundation.Decimal.init(signOf:magnitudeOf:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(signOf:magnitudeOf:)"))]
    pub fn with_sign_of_magnitude_of(
        platform: Platform,
        sign_of: &Decimal,
        magnitude: &Decimal,
    ) -> Decimal {
        let _ = (sign_of, magnitude);
        platform.never()
    }

    /// `Foundation.Decimal.exponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "exponent"))]
    pub fn exponent(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Decimal.significand`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "significand"))]
    pub fn significand(&self) -> Decimal {
        match self.absent {}
    }

    /// `Foundation.Decimal.ulp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ulp"))]
    pub fn ulp(&self) -> Decimal {
        match self.absent {}
    }

    /// `Foundation.Decimal.isCanonical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isCanonical"))]
    pub fn is_canonical(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Decimal.isSignMinus`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSignMinus"))]
    pub fn is_sign_minus(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Decimal.isZero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isZero"))]
    pub fn is_zero(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Decimal.isSubnormal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSubnormal"))]
    pub fn is_subnormal(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Decimal.isNormal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isNormal"))]
    pub fn is_normal(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Decimal.isFinite`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFinite"))]
    pub fn is_finite(&self) -> bool {
        match self.absent {}
    }
}

impl Decimal {
    /// `Foundation.Decimal.isInfinite`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isInfinite"))]
    pub fn is_infinite(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Decimal.isNaN`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isNaN"))]
    pub fn is_na_n(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Decimal.isSignaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSignaling"))]
    pub fn is_signaling(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Decimal.isSignalingNaN`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSignalingNaN"))]
    pub fn is_signaling_na_n(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Decimal.nextUp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nextUp"))]
    pub fn next_up(&self) -> Decimal {
        match self.absent {}
    }

    /// `Foundation.Decimal.nextDown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nextDown"))]
    pub fn next_down(&self) -> Decimal {
        match self.absent {}
    }

    /// `Foundation.Decimal.isEqual(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(to:)"))]
    pub fn is_equal(&self, other: &Decimal) -> bool {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.Decimal.isLess(than:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isLess(than:)"))]
    pub fn is_less(&self, other: &Decimal) -> bool {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.Decimal.isLessThanOrEqualTo(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isLessThanOrEqualTo(_:)"))]
    pub fn is_less_than_or_equal_to(&self, other: &Decimal) -> bool {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.Decimal.isTotallyOrdered(belowOrEqualTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isTotallyOrdered(belowOrEqualTo:)")
    )]
    pub fn is_totally_ordered(&self, other: &Decimal) -> bool {
        let _ = other;
        match self.absent {}
    }
}
