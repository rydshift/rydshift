// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTouch.Phase`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSTouch.Phase"))]
pub struct NsTouchPhase {
    pub(crate) absent: Absent,
}

impl Clone for NsTouchPhase {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTouchPhase {
    /// `AppKit.NSTouch.Phase.began`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "began"))]
    pub fn began(platform: Platform) -> NsTouchPhase {
        platform.never()
    }

    /// `AppKit.NSTouch.Phase.moved`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "moved"))]
    pub fn moved(platform: Platform) -> NsTouchPhase {
        platform.never()
    }

    /// `AppKit.NSTouch.Phase.stationary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "stationary"))]
    pub fn stationary(platform: Platform) -> NsTouchPhase {
        platform.never()
    }

    /// `AppKit.NSTouch.Phase.ended`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ended"))]
    pub fn ended(platform: Platform) -> NsTouchPhase {
        platform.never()
    }

    /// `AppKit.NSTouch.Phase.cancelled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cancelled"))]
    pub fn cancelled(platform: Platform) -> NsTouchPhase {
        platform.never()
    }

    /// `AppKit.NSTouch.Phase.touching`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "touching"))]
    pub fn touching(platform: Platform) -> NsTouchPhase {
        platform.never()
    }

    /// `AppKit.NSTouch.Phase.any`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "any"))]
    pub fn any(platform: Platform) -> NsTouchPhase {
        platform.never()
    }
}

/// `AppKit.NSTouch.TouchType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSTouch.TouchType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTouchTouchType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "direct"))]
    Direct,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "indirect"))]
    Indirect,
}

/// `AppKit.NSTouch.TouchTypeMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSTouch.TouchTypeMask")
)]
pub struct NsTouchTouchTypeMask {
    pub(crate) absent: Absent,
}

impl Clone for NsTouchTouchTypeMask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTouchTouchTypeMask {
    /// `AppKit.NSTouch.TouchTypeMask.init(type:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(type:)"))]
    pub fn with_type(platform: Platform, type_: NsTouchTouchType) -> NsTouchTouchTypeMask {
        let _ = type_;
        platform.never()
    }

    /// `AppKit.NSTouch.TouchTypeMask.direct`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "direct"))]
    pub fn direct(platform: Platform) -> NsTouchTouchTypeMask {
        platform.never()
    }

    /// `AppKit.NSTouch.TouchTypeMask.indirect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "indirect"))]
    pub fn indirect(platform: Platform) -> NsTouchTouchTypeMask {
        platform.never()
    }
}

/// `AppKit.NSTrackingArea`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTrackingArea"))]
pub struct NsTrackingArea {
    pub(crate) absent: Absent,
}

impl Clone for NsTrackingArea {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTrackingArea {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTrackingArea`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTrackingArea> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTrackingArea) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTrackingArea {
    /// `AppKit.NSTrackingArea.rect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rect"))]
    pub fn rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSTrackingArea.options`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "options"))]
    pub fn options(&self) -> NsTrackingAreaOptions {
        match self.absent {}
    }

    /// `AppKit.NSTrackingArea.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTrackingArea> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSTrackingArea.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTrackingArea {
        platform.never()
    }
}

/// `AppKit.NSTrackingArea.Options`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSTrackingArea.Options")
)]
pub struct NsTrackingAreaOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsTrackingAreaOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
