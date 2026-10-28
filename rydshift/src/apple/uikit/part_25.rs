// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsShadow {
    /// `UIKit.NSShadow.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsShadow {
        platform.never()
    }

    /// `UIKit.NSShadow.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsShadow> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.NSShadow.shadowOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowOffset"))]
    pub fn shadow_offset(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.NSShadow.shadowOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowOffset", set))]
    pub fn set_shadow_offset(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSShadow.shadowBlurRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowBlurRadius"))]
    pub fn shadow_blur_radius(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSShadow.shadowBlurRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowBlurRadius", set))]
    pub fn set_shadow_blur_radius(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSShadow.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.NSShadow.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.NSStringDrawingContext`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSStringDrawingContext"))]
pub struct NsStringDrawingContext {
    pub(crate) absent: Absent,
}

impl Clone for NsStringDrawingContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsStringDrawingContext {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSStringDrawingContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsStringDrawingContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsStringDrawingContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsStringDrawingContext {
    /// `UIKit.NSStringDrawingContext.minimumScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumScaleFactor"))]
    pub fn minimum_scale_factor(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSStringDrawingContext.minimumScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumScaleFactor", set))]
    pub fn set_minimum_scale_factor(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSStringDrawingContext.actualScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "actualScaleFactor"))]
    pub fn actual_scale_factor(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.NSStringDrawingContext.totalBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "totalBounds"))]
    pub fn total_bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.NSStringDrawingContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsStringDrawingContext {
        platform.never()
    }
}

/// `UIKit.NSStringDrawingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSStringDrawingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsStringDrawingOptions(pub isize);

impl std::ops::BitOr for NsStringDrawingOptions {
    type Output = NsStringDrawingOptions;

    fn bitor(self, other: NsStringDrawingOptions) -> NsStringDrawingOptions {
        NsStringDrawingOptions(self.0 | other.0)
    }
}

impl NsStringDrawingOptions {
    /// `UIKit.NSStringDrawingOptions.usesLineFragmentOrigin`.
    pub const USES_LINE_FRAGMENT_ORIGIN: NsStringDrawingOptions = NsStringDrawingOptions(1);

    /// `UIKit.NSStringDrawingOptions.usesFontLeading`.
    pub const USES_FONT_LEADING: NsStringDrawingOptions = NsStringDrawingOptions(2);

    /// `UIKit.NSStringDrawingOptions.usesDeviceMetrics`.
    pub const USES_DEVICE_METRICS: NsStringDrawingOptions = NsStringDrawingOptions(8);

    /// `UIKit.NSStringDrawingOptions.truncatesLastVisibleLine`.
    pub const TRUNCATES_LAST_VISIBLE_LINE: NsStringDrawingOptions = NsStringDrawingOptions(32);

    /// `UIKit.NSStringDrawingOptions.optionsResolvesNaturalAlignmentWithBaseWritingDirection`.
    pub const OPTIONS_RESOLVES_NATURAL_ALIGNMENT_WITH_BASE_WRITING_DIRECTION:
        NsStringDrawingOptions = NsStringDrawingOptions(512);
}

/// `UIKit.NSTextAlignment`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.NSTextAlignment"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextAlignment(pub isize);

impl NsTextAlignment {
    /// `UIKit.NSTextAlignment.left`.
    pub const LEFT: NsTextAlignment = NsTextAlignment(0);

    /// `UIKit.NSTextAlignment.center`.
    pub const CENTER: NsTextAlignment = NsTextAlignment(2);

    /// `UIKit.NSTextAlignment.right`.
    pub const RIGHT: NsTextAlignment = NsTextAlignment(1);

    /// `UIKit.NSTextAlignment.justified`.
    pub const JUSTIFIED: NsTextAlignment = NsTextAlignment(3);

    /// `UIKit.NSTextAlignment.natural`.
    pub const NATURAL: NsTextAlignment = NsTextAlignment(4);
}

/// `UIKit.NSTextAttachment`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSTextAttachment"))]
pub struct NsTextAttachment {
    pub(crate) absent: Absent,
}

impl Clone for NsTextAttachment {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextAttachment {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSTextAttachment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextAttachment> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextAttachment) -> bool {
        let _ = other;
        match self.absent {}
    }
}
