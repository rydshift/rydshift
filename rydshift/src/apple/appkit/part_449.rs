// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsTrackingAreaOptions {
    /// `AppKit.NSTrackingArea.Options.mouseEnteredAndExited`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "mouseEnteredAndExited")
    )]
    pub fn mouse_entered_and_exited(platform: Platform) -> NsTrackingAreaOptions {
        platform.never()
    }

    /// `AppKit.NSTrackingArea.Options.mouseMoved`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "mouseMoved"))]
    pub fn mouse_moved(platform: Platform) -> NsTrackingAreaOptions {
        platform.never()
    }

    /// `AppKit.NSTrackingArea.Options.cursorUpdate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cursorUpdate"))]
    pub fn cursor_update(platform: Platform) -> NsTrackingAreaOptions {
        platform.never()
    }

    /// `AppKit.NSTrackingArea.Options.activeWhenFirstResponder`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "activeWhenFirstResponder")
    )]
    pub fn active_when_first_responder(platform: Platform) -> NsTrackingAreaOptions {
        platform.never()
    }

    /// `AppKit.NSTrackingArea.Options.activeInKeyWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "activeInKeyWindow"))]
    pub fn active_in_key_window(platform: Platform) -> NsTrackingAreaOptions {
        platform.never()
    }

    /// `AppKit.NSTrackingArea.Options.activeInActiveApp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "activeInActiveApp"))]
    pub fn active_in_active_app(platform: Platform) -> NsTrackingAreaOptions {
        platform.never()
    }

    /// `AppKit.NSTrackingArea.Options.activeAlways`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "activeAlways"))]
    pub fn active_always(platform: Platform) -> NsTrackingAreaOptions {
        platform.never()
    }

    /// `AppKit.NSTrackingArea.Options.assumeInside`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "assumeInside"))]
    pub fn assume_inside(platform: Platform) -> NsTrackingAreaOptions {
        platform.never()
    }

    /// `AppKit.NSTrackingArea.Options.inVisibleRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inVisibleRect"))]
    pub fn in_visible_rect(platform: Platform) -> NsTrackingAreaOptions {
        platform.never()
    }

    /// `AppKit.NSTrackingArea.Options.enabledDuringMouseDrag`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "enabledDuringMouseDrag")
    )]
    pub fn enabled_during_mouse_drag(platform: Platform) -> NsTrackingAreaOptions {
        platform.never()
    }
}

/// `AppKit.NSTrackingSeparatorToolbarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTrackingSeparatorToolbarItem", main_actor)
)]
pub struct NsTrackingSeparatorToolbarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTrackingSeparatorToolbarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTrackingSeparatorToolbarItem {
    /// The value as a `AppKit.NSToolbarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_toolbar_item(&self) -> NsToolbarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTrackingSeparatorToolbarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTrackingSeparatorToolbarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTrackingSeparatorToolbarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
