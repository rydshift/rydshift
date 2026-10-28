// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsNumber {
    /// `Foundation.NSNumber.init(integerLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(integerLiteral:)"))]
    pub fn with_integer_literal(platform: Platform, value: isize) -> NsNumber {
        let _ = value;
        platform.never()
    }

    /// `Foundation.NSNumber.init(floatLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(floatLiteral:)"))]
    pub fn with_float_literal(platform: Platform, value: f64) -> NsNumber {
        let _ = value;
        platform.never()
    }

    /// `Foundation.NSNumber.init(booleanLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(booleanLiteral:)"))]
    pub fn with_boolean_literal(platform: Platform, value: bool) -> NsNumber {
        let _ = value;
        platform.never()
    }

    /// `Foundation.NSNumber.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsNumber> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSNumber.init(value:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(value:)"))]
    pub fn with_value_u8(platform: Platform, value: u8) -> NsNumber {
        let _ = value;
        platform.never()
    }

    /// `Foundation.NSNumber.init(value:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(value:)"))]
    pub fn with_value_i16(platform: Platform, value: i16) -> NsNumber {
        let _ = value;
        platform.never()
    }

    /// `Foundation.NSNumber.init(value:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(value:)"))]
    pub fn with_value_u16(platform: Platform, value: u16) -> NsNumber {
        let _ = value;
        platform.never()
    }

    /// `Foundation.NSNumber.init(value:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(value:)"))]
    pub fn with_value_i32(platform: Platform, value: i32) -> NsNumber {
        let _ = value;
        platform.never()
    }

    /// `Foundation.NSNumber.init(value:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(value:)"))]
    pub fn with_value_u32(platform: Platform, value: u32) -> NsNumber {
        let _ = value;
        platform.never()
    }

    /// `Foundation.NSNumber.init(value:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(value:)"))]
    pub fn with_value_i64(platform: Platform, value: i64) -> NsNumber {
        let _ = value;
        platform.never()
    }
}

impl NsNumber {
    /// `Foundation.NSNumber.init(value:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(value:)"))]
    pub fn with_value_u64(platform: Platform, value: u64) -> NsNumber {
        let _ = value;
        platform.never()
    }

    /// `Foundation.NSNumber.init(value:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(value:)"))]
    pub fn with_value_f32(platform: Platform, value: f32) -> NsNumber {
        let _ = value;
        platform.never()
    }

    /// `Foundation.NSNumber.init(value:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(value:)"))]
    pub fn with_value_f64(platform: Platform, value: f64) -> NsNumber {
        let _ = value;
        platform.never()
    }

    /// `Foundation.NSNumber.init(value:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(value:)"))]
    pub fn with_value_bool(platform: Platform, value: bool) -> NsNumber {
        let _ = value;
        platform.never()
    }

    /// `Foundation.NSNumber.init(value:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(value:)"))]
    pub fn with_value_isize(platform: Platform, value: isize) -> NsNumber {
        let _ = value;
        platform.never()
    }

    /// `Foundation.NSNumber.uint8Value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "uint8Value"))]
    pub fn uint8_value(&self) -> u8 {
        match self.absent {}
    }

    /// `Foundation.NSNumber.int16Value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "int16Value"))]
    pub fn int16_value(&self) -> i16 {
        match self.absent {}
    }

    /// `Foundation.NSNumber.uint16Value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "uint16Value"))]
    pub fn uint16_value(&self) -> u16 {
        match self.absent {}
    }

    /// `Foundation.NSNumber.int32Value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "int32Value"))]
    pub fn int32_value(&self) -> i32 {
        match self.absent {}
    }

    /// `Foundation.NSNumber.uint32Value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "uint32Value"))]
    pub fn uint32_value(&self) -> u32 {
        match self.absent {}
    }
}

impl NsNumber {
    /// `Foundation.NSNumber.int64Value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "int64Value"))]
    pub fn int64_value(&self) -> i64 {
        match self.absent {}
    }

    /// `Foundation.NSNumber.uint64Value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "uint64Value"))]
    pub fn uint64_value(&self) -> u64 {
        match self.absent {}
    }

    /// `Foundation.NSNumber.floatValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "floatValue"))]
    pub fn float_value(&self) -> f32 {
        match self.absent {}
    }

    /// `Foundation.NSNumber.doubleValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "doubleValue"))]
    pub fn double_value(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.NSNumber.boolValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "boolValue"))]
    pub fn bool_value(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSNumber.intValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intValue"))]
    pub fn int_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSNumber.stringValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stringValue"))]
    pub fn string_value(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSNumber.compare(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:)"))]
    pub fn compare(&self, other_number: &NsNumber) -> ComparisonResult {
        let _ = other_number;
        match self.absent {}
    }

    /// `Foundation.NSNumber.isEqual(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(to:)"))]
    pub fn is_equal(&self, number: &NsNumber) -> bool {
        let _ = number;
        match self.absent {}
    }

    /// `Foundation.NSNumber.description(withLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "description(withLocale:)"))]
    pub fn description(&self, locale: Option<&NsObject>) -> String {
        let _ = locale;
        match self.absent {}
    }
}
