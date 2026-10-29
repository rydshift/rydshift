// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsUserUnixTask {
    /// `Foundation.NSUserUnixTask.standardInput`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "standardInput", available = "macOS 15.0")
    )]
    pub fn standard_input(&self) -> Option<FileHandle> {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserUnixTask.standardInput`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "standardInput", set, available = "macOS 15.0")
    )]
    pub fn set_standard_input(&self, value: Option<&FileHandle>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSUserUnixTask.standardOutput`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "standardOutput", available = "macOS 15.0")
    )]
    pub fn standard_output(&self) -> Option<FileHandle> {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserUnixTask.standardOutput`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "standardOutput", set, available = "macOS 15.0")
    )]
    pub fn set_standard_output(&self, value: Option<&FileHandle>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSUserUnixTask.standardError`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "standardError", available = "macOS 15.0")
    )]
    pub fn standard_error(&self) -> Option<FileHandle> {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserUnixTask.standardError`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "standardError", set, available = "macOS 15.0")
    )]
    pub fn set_standard_error(&self, value: Option<&FileHandle>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSUserUnixTask.init(url:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(url:)", throws, available = "macOS 15.0")
    )]
    pub fn with_url(platform: Platform, url: &Url) -> Result<NsUserUnixTask, Error> {
        let _ = url;
        platform.never()
    }

    /// `Foundation.NSUserUnixTask.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> NsUserUnixTask {
        platform.never()
    }
}

/// `Foundation.NSValue`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSValue"))]
pub struct NsValue {
    pub(crate) absent: Absent,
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
}
