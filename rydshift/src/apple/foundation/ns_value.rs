// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSValue`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSValue"))]
pub struct NsValue {
    absent: Absent,
}

impl Clone for NsValue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsValue {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsValue> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsValue) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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

    /// `Foundation.NSValue.sizeValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sizeValue", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn size_value(&self) -> CgSize {
        match self.absent {}
    }
}

impl NsValue {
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
}

/// `Foundation.NSWhoseSpecifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSWhoseSpecifier",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsWhoseSpecifier {
    absent: Absent,
}

impl Clone for NsWhoseSpecifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsWhoseSpecifier {
    /// The value as a `Foundation.NSScriptObjectSpecifier`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_script_object_specifier(&self) -> NsScriptObjectSpecifier {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSWhoseSpecifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsWhoseSpecifier> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsWhoseSpecifier) -> bool {
        let _ = other;
        match self.absent {}
    }
}
