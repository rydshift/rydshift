// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsValue {
    /// `Foundation.NSValue.init(range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(range:)"))]
    pub fn with_range(platform: Platform, range: NsRange) -> NsValue {
        let _ = range;
        platform.never()
    }

    /// `Foundation.NSValue.rangeValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rangeValue"))]
    pub fn range_value(&self) -> NsRange {
        match self.absent {}
    }

    /// `Foundation.NSValue.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsValue> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSValue.init(nonretainedObject:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nonretainedObject:)"))]
    pub fn with_nonretained_object(platform: Platform, an_object: Option<&NsObject>) -> NsValue {
        let _ = an_object;
        platform.never()
    }

    /// `Foundation.NSValue.isEqual(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(to:)"))]
    pub fn is_equal(&self, value: &NsValue) -> bool {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSValue.init(point:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(point:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_point(platform: Platform, point: CgPoint) -> NsValue {
        let _ = point;
        platform.never()
    }

    /// `Foundation.NSValue.init(size:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(size:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_size(platform: Platform, size: CgSize) -> NsValue {
        let _ = size;
        platform.never()
    }

    /// `Foundation.NSValue.init(rect:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rect:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_rect(platform: Platform, rect: CgRect) -> NsValue {
        let _ = rect;
        platform.never()
    }

    /// `Foundation.NSValue.init(edgeInsets:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(edgeInsets:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_edge_insets(platform: Platform, insets: NsEdgeInsets) -> NsValue {
        let _ = insets;
        platform.never()
    }

    /// `Foundation.NSValue.pointValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "pointValue", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn point_value(&self) -> CgPoint {
        match self.absent {}
    }
}

impl NsValue {
    /// `Foundation.NSValue.sizeValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sizeValue", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn size_value(&self) -> CgSize {
        match self.absent {}
    }

    /// `Foundation.NSValue.rectValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "rectValue", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn rect_value(&self) -> CgRect {
        match self.absent {}
    }

    /// `Foundation.NSValue.edgeInsetsValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "edgeInsetsValue",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn edge_insets_value(&self) -> NsEdgeInsets {
        match self.absent {}
    }

    /// `Foundation.NSValue.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsValue {
        platform.never()
    }

    /// `Foundation.NSValue.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSValue.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSValueTransformerName`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSValueTransformerName")
)]
pub struct NsValueTransformerName {
    pub(crate) absent: Absent,
}

impl Clone for NsValueTransformerName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsValueTransformerName {
    /// `Foundation.NSValueTransformerName.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsValueTransformerName {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSValueTransformerName.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsValueTransformerName {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSValueTransformerName.negateBooleanTransformerName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "negateBooleanTransformerName")
    )]
    pub fn negate_boolean_transformer_name(platform: Platform) -> NsValueTransformerName {
        platform.never()
    }

    /// `Foundation.NSValueTransformerName.isNilTransformerName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isNilTransformerName")
    )]
    pub fn is_nil_transformer_name(platform: Platform) -> NsValueTransformerName {
        platform.never()
    }

    /// `Foundation.NSValueTransformerName.isNotNilTransformerName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isNotNilTransformerName")
    )]
    pub fn is_not_nil_transformer_name(platform: Platform) -> NsValueTransformerName {
        platform.never()
    }

    /// `Foundation.NSValueTransformerName.secureUnarchiveFromDataTransformerName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "secureUnarchiveFromDataTransformerName")
    )]
    pub fn secure_unarchive_from_data_transformer_name(
        platform: Platform,
    ) -> NsValueTransformerName {
        platform.never()
    }
}
