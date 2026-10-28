// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSAttributedString.TextHighlightStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSAttributedString.TextHighlightStyle")
)]
pub struct NsAttributedStringTextHighlightStyle {
    pub(crate) absent: Absent,
}

impl Clone for NsAttributedStringTextHighlightStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAttributedStringTextHighlightStyle {
    /// `AppKit.NSAttributedString.TextHighlightStyle.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", module = "AppKit"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsAttributedStringTextHighlightStyle {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextHighlightStyle.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", module = "AppKit")
    )]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAttributedStringTextHighlightStyle {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextHighlightStyle.default`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "default", module = "AppKit")
    )]
    pub fn default(platform: Platform) -> NsAttributedStringTextHighlightStyle {
        platform.never()
    }
}

/// `Foundation.NSAttributedString.TextLayoutSectionKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSAttributedString.TextLayoutSectionKey")
)]
pub struct NsAttributedStringTextLayoutSectionKey {
    pub(crate) absent: Absent,
}

impl Clone for NsAttributedStringTextLayoutSectionKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAttributedStringTextLayoutSectionKey {
    /// `AppKit.NSAttributedString.TextLayoutSectionKey.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", module = "AppKit")
    )]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAttributedStringTextLayoutSectionKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextLayoutSectionKey.orientation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "orientation", module = "AppKit")
    )]
    pub fn orientation(platform: Platform) -> NsAttributedStringTextLayoutSectionKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextLayoutSectionKey.range`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "range", module = "AppKit")
    )]
    pub fn range(platform: Platform) -> NsAttributedStringTextLayoutSectionKey {
        platform.never()
    }
}

/// `AppKit.NSBezierPath`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSBezierPath"))]
pub struct NsBezierPath {
    pub(crate) absent: Absent,
}

impl Clone for NsBezierPath {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsBezierPath {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSBezierPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsBezierPath> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsBezierPath) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsBezierPath {
    /// `AppKit.NSBezierPath.init(rect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rect:)"))]
    pub fn with_rect(platform: Platform, rect: CgRect) -> NsBezierPath {
        let _ = rect;
        platform.never()
    }

    /// `AppKit.NSBezierPath.init(ovalIn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(ovalIn:)"))]
    pub fn with_oval_in(platform: Platform, rect: CgRect) -> NsBezierPath {
        let _ = rect;
        platform.never()
    }

    /// `AppKit.NSBezierPath.init(roundedRect:xRadius:yRadius:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(roundedRect:xRadius:yRadius:)")
    )]
    pub fn with_rounded_rect_x_radius_y_radius(
        platform: Platform,
        rect: CgRect,
        x_radius: f64,
        y_radius: f64,
    ) -> NsBezierPath {
        let _ = (rect, x_radius, y_radius);
        platform.never()
    }

    /// `AppKit.NSBezierPath.init(cgPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgPath:)"))]
    pub fn with_cg_path(platform: Platform, cg_path: &CgPath) -> NsBezierPath {
        let _ = cg_path;
        platform.never()
    }

    /// `AppKit.NSBezierPath.cgPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cgPath"))]
    pub fn cg_path(&self) -> CgPath {
        match self.absent {}
    }

    /// Sets `AppKit.NSBezierPath.cgPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cgPath", set))]
    pub fn set_cg_path(&self, value: &CgPath) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.fill(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "fill(_:)"))]
    pub fn fill_cg_rect(platform: Platform, rect: CgRect) {
        let _ = rect;
        platform.never()
    }

    /// `AppKit.NSBezierPath.stroke(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "stroke(_:)"))]
    pub fn stroke_cg_rect(platform: Platform, rect: CgRect) {
        let _ = rect;
        platform.never()
    }

    /// `AppKit.NSBezierPath.clip(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "clip(_:)"))]
    pub fn clip(platform: Platform, rect: CgRect) {
        let _ = rect;
        platform.never()
    }

    /// `AppKit.NSBezierPath.strokeLine(from:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "strokeLine(from:to:)"))]
    pub fn stroke_line(platform: Platform, point_1: CgPoint, point_2: CgPoint) {
        let _ = (point_1, point_2);
        platform.never()
    }
}
