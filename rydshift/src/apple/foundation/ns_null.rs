// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSNull`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSNull"))]
pub struct NsNull {
    absent: Absent,
}

impl Clone for NsNull {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsNull {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSNull`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsNull> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsNull) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsNull {
    /// `Foundation.NSNull.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsNull> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSNull.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsNull {
        platform.never()
    }
}

/// `Foundation.NSNumber`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSNumber"))]
pub struct NsNumber {
    absent: Absent,
}

impl Clone for NsNumber {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsNumber {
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

    /// The value, where `object` is a `Foundation.NSNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsNumber> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsNumber) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
