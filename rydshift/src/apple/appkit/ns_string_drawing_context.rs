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
    rydshift_tool::apple(raw = "Foundation.NSString.DrawingOptions", options)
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
    /// `Foundation.NSString.DrawingOptions.usesLineFragmentOrigin`.
    pub const USES_LINE_FRAGMENT_ORIGIN: NsStringDrawingOptions = NsStringDrawingOptions(1);

    /// `Foundation.NSString.DrawingOptions.usesFontLeading`.
    pub const USES_FONT_LEADING: NsStringDrawingOptions = NsStringDrawingOptions(2);

    /// `Foundation.NSString.DrawingOptions.usesDeviceMetrics`.
    pub const USES_DEVICE_METRICS: NsStringDrawingOptions = NsStringDrawingOptions(8);

    /// `Foundation.NSString.DrawingOptions.truncatesLastVisibleLine`.
    pub const TRUNCATES_LAST_VISIBLE_LINE: NsStringDrawingOptions = NsStringDrawingOptions(32);

    /// `Foundation.NSString.DrawingOptions.optionsResolvesNaturalAlignmentWithBaseWritingDirection`.
    pub const OPTIONS_RESOLVES_NATURAL_ALIGNMENT_WITH_BASE_WRITING_DIRECTION:
        NsStringDrawingOptions = NsStringDrawingOptions(512);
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
