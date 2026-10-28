// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.NSShadow`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSShadow"))]
pub struct NsShadow {
    pub(crate) absent: Absent,
}

impl Clone for NsShadow {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsShadow {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSShadow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsShadow> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsShadow) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
    rydshift_tool::apple(structure = "UIKit.NSStringDrawingOptions")
)]
pub struct NsStringDrawingOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsStringDrawingOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsStringDrawingOptions {
    /// `UIKit.NSStringDrawingOptions.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> NsStringDrawingOptions {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.NSStringDrawingOptions.usesLineFragmentOrigin`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "usesLineFragmentOrigin")
    )]
    pub fn uses_line_fragment_origin(platform: Platform) -> NsStringDrawingOptions {
        platform.never()
    }

    /// `UIKit.NSStringDrawingOptions.usesFontLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "usesFontLeading"))]
    pub fn uses_font_leading(platform: Platform) -> NsStringDrawingOptions {
        platform.never()
    }

    /// `UIKit.NSStringDrawingOptions.usesDeviceMetrics`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "usesDeviceMetrics"))]
    pub fn uses_device_metrics(platform: Platform) -> NsStringDrawingOptions {
        platform.never()
    }

    /// `UIKit.NSStringDrawingOptions.truncatesLastVisibleLine`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "truncatesLastVisibleLine")
    )]
    pub fn truncates_last_visible_line(platform: Platform) -> NsStringDrawingOptions {
        platform.never()
    }

    /// `UIKit.NSStringDrawingOptions.optionsResolvesNaturalAlignmentWithBaseWritingDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "optionsResolvesNaturalAlignmentWithBaseWritingDirection",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn options_resolves_natural_alignment_with_base_writing_direction(
        platform: Platform,
        since: SinceIos26_0Catalyst26_0,
    ) -> NsStringDrawingOptions {
        let _ = since;
        platform.never()
    }
}
