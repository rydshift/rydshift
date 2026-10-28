// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSStoryboard`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSStoryboard"))]
pub struct NsStoryboard {
    pub(crate) absent: Absent,
}

impl Clone for NsStoryboard {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsStoryboard {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSStoryboard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsStoryboard> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsStoryboard) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsStoryboard {
    /// `AppKit.NSStoryboard.main`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "main"))]
    pub fn main(platform: Platform) -> Option<NsStoryboard> {
        platform.never()
    }

    /// `AppKit.NSStoryboard.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsStoryboard {
        platform.never()
    }
}

/// `AppKit.NSStoryboardSegue`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSStoryboardSegue"))]
pub struct NsStoryboardSegue {
    pub(crate) absent: Absent,
}

impl Clone for NsStoryboardSegue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsStoryboardSegue {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSStoryboardSegue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsStoryboardSegue> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsStoryboardSegue) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsStoryboardSegue {
    /// `AppKit.NSStoryboardSegue.perform()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "perform()"))]
    pub fn perform(&self) {
        match self.absent {}
    }

    /// `AppKit.NSStoryboardSegue.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsStoryboardSegue {
        platform.never()
    }
}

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
