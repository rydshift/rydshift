// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSStringDrawingContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSStringDrawingContext")
)]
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

    /// The value, where `object` is a `AppKit.NSStringDrawingContext`.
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
    /// `AppKit.NSStringDrawingContext.minimumScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumScaleFactor"))]
    pub fn minimum_scale_factor(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSStringDrawingContext.minimumScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumScaleFactor", set))]
    pub fn set_minimum_scale_factor(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStringDrawingContext.actualScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "actualScaleFactor"))]
    pub fn actual_scale_factor(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSStringDrawingContext.totalBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "totalBounds"))]
    pub fn total_bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSStringDrawingContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsStringDrawingContext {
        platform.never()
    }
}

/// `Foundation.NSString.DrawingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSString.DrawingOptions")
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
    /// `AppKit.NSString.DrawingOptions.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", module = "AppKit")
    )]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> NsStringDrawingOptions {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSString.DrawingOptions.usesLineFragmentOrigin`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "usesLineFragmentOrigin", module = "AppKit")
    )]
    pub fn uses_line_fragment_origin(platform: Platform) -> NsStringDrawingOptions {
        platform.never()
    }

    /// `AppKit.NSString.DrawingOptions.usesFontLeading`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "usesFontLeading", module = "AppKit")
    )]
    pub fn uses_font_leading(platform: Platform) -> NsStringDrawingOptions {
        platform.never()
    }

    /// `AppKit.NSString.DrawingOptions.usesDeviceMetrics`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "usesDeviceMetrics", module = "AppKit")
    )]
    pub fn uses_device_metrics(platform: Platform) -> NsStringDrawingOptions {
        platform.never()
    }

    /// `AppKit.NSString.DrawingOptions.truncatesLastVisibleLine`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "truncatesLastVisibleLine", module = "AppKit")
    )]
    pub fn truncates_last_visible_line(platform: Platform) -> NsStringDrawingOptions {
        platform.never()
    }

    /// `AppKit.NSString.DrawingOptions.optionsResolvesNaturalAlignmentWithBaseWritingDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "optionsResolvesNaturalAlignmentWithBaseWritingDirection",
            available = "macOS 26.0",
            module = "AppKit"
        )
    )]
    pub fn options_resolves_natural_alignment_with_base_writing_direction(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsStringDrawingOptions {
        let _ = since;
        platform.never()
    }
}

/// `AppKit.NSSwitch`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSSwitch", main_actor))]
pub struct NsSwitch {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSwitch {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSwitch {
    /// The value as a `AppKit.NSControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_control(&self) -> NsControl {
        match self.absent {}
    }

    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSSwitch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSwitch> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSwitch) -> bool {
        let _ = other;
        match self.absent {}
    }
}
