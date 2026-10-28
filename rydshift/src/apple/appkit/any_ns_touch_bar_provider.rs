// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSTouchBarProvider`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSTouchBarProvider"))]
pub struct AnyNsTouchBarProvider {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTouchBarProvider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTouchBarProvider {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTouchBarProvider) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSTouch.Phase`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSTouch.Phase", options))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTouchPhase(pub usize);

impl std::ops::BitOr for NsTouchPhase {
    type Output = NsTouchPhase;

    fn bitor(self, other: NsTouchPhase) -> NsTouchPhase {
        NsTouchPhase(self.0 | other.0)
    }
}

impl NsTouchPhase {
    /// `AppKit.NSTouch.Phase.began`.
    pub const BEGAN: NsTouchPhase = NsTouchPhase(1);

    /// `AppKit.NSTouch.Phase.moved`.
    pub const MOVED: NsTouchPhase = NsTouchPhase(2);

    /// `AppKit.NSTouch.Phase.stationary`.
    pub const STATIONARY: NsTouchPhase = NsTouchPhase(4);

    /// `AppKit.NSTouch.Phase.ended`.
    pub const ENDED: NsTouchPhase = NsTouchPhase(8);

    /// `AppKit.NSTouch.Phase.cancelled`.
    pub const CANCELLED: NsTouchPhase = NsTouchPhase(16);

    /// `AppKit.NSTouch.Phase.touching`.
    pub const TOUCHING: NsTouchPhase = NsTouchPhase(7);

    /// `AppKit.NSTouch.Phase.any`.
    pub const ANY: NsTouchPhase = NsTouchPhase(18446744073709551615);
}

/// `AppKit.NSTouch.TouchType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSTouch.TouchType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTouchTouchType(pub isize);

impl NsTouchTouchType {
    /// `AppKit.NSTouch.TouchType.direct`.
    pub const DIRECT: NsTouchTouchType = NsTouchTouchType(0);

    /// `AppKit.NSTouch.TouchType.indirect`.
    pub const INDIRECT: NsTouchTouchType = NsTouchTouchType(1);
}

/// `AppKit.NSTouch.TouchTypeMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTouch.TouchTypeMask", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTouchTouchTypeMask(pub usize);

impl std::ops::BitOr for NsTouchTouchTypeMask {
    type Output = NsTouchTouchTypeMask;

    fn bitor(self, other: NsTouchTouchTypeMask) -> NsTouchTouchTypeMask {
        NsTouchTouchTypeMask(self.0 | other.0)
    }
}

impl NsTouchTouchTypeMask {
    /// `AppKit.NSTouch.TouchTypeMask.direct`.
    pub const DIRECT: NsTouchTouchTypeMask = NsTouchTouchTypeMask(1);

    /// `AppKit.NSTouch.TouchTypeMask.indirect`.
    pub const INDIRECT: NsTouchTouchTypeMask = NsTouchTouchTypeMask(2);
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

    /// `AppKit.NSTrackingArea.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSTrackingArea.Options`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTrackingArea.Options", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTrackingAreaOptions(pub usize);

impl std::ops::BitOr for NsTrackingAreaOptions {
    type Output = NsTrackingAreaOptions;

    fn bitor(self, other: NsTrackingAreaOptions) -> NsTrackingAreaOptions {
        NsTrackingAreaOptions(self.0 | other.0)
    }
}

impl NsTrackingAreaOptions {
    /// `AppKit.NSTrackingArea.Options.mouseEnteredAndExited`.
    pub const MOUSE_ENTERED_AND_EXITED: NsTrackingAreaOptions = NsTrackingAreaOptions(1);

    /// `AppKit.NSTrackingArea.Options.mouseMoved`.
    pub const MOUSE_MOVED: NsTrackingAreaOptions = NsTrackingAreaOptions(2);

    /// `AppKit.NSTrackingArea.Options.cursorUpdate`.
    pub const CURSOR_UPDATE: NsTrackingAreaOptions = NsTrackingAreaOptions(4);

    /// `AppKit.NSTrackingArea.Options.activeWhenFirstResponder`.
    pub const ACTIVE_WHEN_FIRST_RESPONDER: NsTrackingAreaOptions = NsTrackingAreaOptions(16);

    /// `AppKit.NSTrackingArea.Options.activeInKeyWindow`.
    pub const ACTIVE_IN_KEY_WINDOW: NsTrackingAreaOptions = NsTrackingAreaOptions(32);

    /// `AppKit.NSTrackingArea.Options.activeInActiveApp`.
    pub const ACTIVE_IN_ACTIVE_APP: NsTrackingAreaOptions = NsTrackingAreaOptions(64);

    /// `AppKit.NSTrackingArea.Options.activeAlways`.
    pub const ACTIVE_ALWAYS: NsTrackingAreaOptions = NsTrackingAreaOptions(128);

    /// `AppKit.NSTrackingArea.Options.assumeInside`.
    pub const ASSUME_INSIDE: NsTrackingAreaOptions = NsTrackingAreaOptions(256);

    /// `AppKit.NSTrackingArea.Options.inVisibleRect`.
    pub const IN_VISIBLE_RECT: NsTrackingAreaOptions = NsTrackingAreaOptions(512);

    /// `AppKit.NSTrackingArea.Options.enabledDuringMouseDrag`.
    pub const ENABLED_DURING_MOUSE_DRAG: NsTrackingAreaOptions = NsTrackingAreaOptions(1024);
}
