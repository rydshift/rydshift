// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `Foundation.NSNumber.decimalValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "decimalValue"))]
    pub fn decimal_value(&self) -> Decimal {
        match self.absent {}
    }
}

impl NsNumber {
    /// `Foundation.NSNumber.init(range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(range:)"))]
    pub fn with_range(platform: Platform, range: NsRange) -> NsNumber {
        let _ = range;
        platform.never()
    }

    /// `Foundation.NSNumber.init(point:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(point:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_point(platform: Platform, point: CgPoint) -> NsNumber {
        let _ = point;
        platform.never()
    }

    /// `Foundation.NSNumber.init(size:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(size:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_size(platform: Platform, size: CgSize) -> NsNumber {
        let _ = size;
        platform.never()
    }

    /// `Foundation.NSNumber.init(rect:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rect:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_rect(platform: Platform, rect: CgRect) -> NsNumber {
        let _ = rect;
        platform.never()
    }

    /// `Foundation.NSNumber.init(edgeInsets:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(edgeInsets:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_edge_insets(platform: Platform, insets: NsEdgeInsets) -> NsNumber {
        let _ = insets;
        platform.never()
    }

    /// `Foundation.NSNumber.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsNumber {
        platform.never()
    }
}

/// `ObjectiveC.NSObject`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "ObjectiveC.NSObject"))]
pub struct NsObject {
    absent: Absent,
}

impl Clone for NsObject {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsObject {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsObject) -> bool {
        let _ = other;
        match self.absent {}
    }
}
