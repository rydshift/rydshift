// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsEvent {
    /// `AppKit.NSEvent.pressedMouseButtons`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "pressedMouseButtons")
    )]
    pub fn pressed_mouse_buttons(platform: Platform) -> isize {
        platform.never()
    }

    /// `AppKit.NSEvent.doubleClickInterval`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "doubleClickInterval")
    )]
    pub fn double_click_interval(platform: Platform) -> f64 {
        platform.never()
    }

    /// `AppKit.NSEvent.keyRepeatDelay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "keyRepeatDelay"))]
    pub fn key_repeat_delay(platform: Platform) -> f64 {
        platform.never()
    }

    /// `AppKit.NSEvent.keyRepeatInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "keyRepeatInterval"))]
    pub fn key_repeat_interval(platform: Platform) -> f64 {
        platform.never()
    }

    /// `AppKit.NSEvent.removeMonitor(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "removeMonitor(_:)"))]
    pub fn remove_monitor(platform: Platform, event_monitor: &NsObject) {
        let _ = event_monitor;
        platform.never()
    }

    /// `AppKit.NSEvent.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsEvent> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSEvent.foreverDuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "foreverDuration"))]
    pub fn forever_duration(platform: Platform) -> f64 {
        platform.never()
    }

    /// `AppKit.NSEvent.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsEvent {
        platform.never()
    }

    /// `AppKit.NSEvent.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSEvent.ButtonMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSEvent.ButtonMask")
)]
pub struct NsEventButtonMask {
    pub(crate) absent: Absent,
}

impl Clone for NsEventButtonMask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsEventButtonMask {
    /// `AppKit.NSEvent.ButtonMask.penTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "penTip"))]
    pub fn pen_tip(platform: Platform) -> NsEventButtonMask {
        platform.never()
    }

    /// `AppKit.NSEvent.ButtonMask.penLowerSide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "penLowerSide"))]
    pub fn pen_lower_side(platform: Platform) -> NsEventButtonMask {
        platform.never()
    }

    /// `AppKit.NSEvent.ButtonMask.penUpperSide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "penUpperSide"))]
    pub fn pen_upper_side(platform: Platform) -> NsEventButtonMask {
        platform.never()
    }
}

/// `AppKit.NSEvent.EventSubtype`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSEvent.EventSubtype"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsEventEventSubtype {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "windowExposed"))]
    WindowExposed,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "applicationActivated"))]
    ApplicationActivated,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "applicationDeactivated"))]
    ApplicationDeactivated,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "windowMoved"))]
    WindowMoved,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "screenChanged"))]
    ScreenChanged,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "touch"))]
    Touch,
}

/// `AppKit.NSEvent.EventTypeMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSEvent.EventTypeMask")
)]
pub struct NsEventEventTypeMask {
    pub(crate) absent: Absent,
}

impl Clone for NsEventEventTypeMask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsEventEventTypeMask {
    /// `AppKit.NSEvent.EventTypeMask.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: u64) -> NsEventEventTypeMask {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSEvent.EventTypeMask.leftMouseDown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "leftMouseDown"))]
    pub fn left_mouse_down(platform: Platform) -> NsEventEventTypeMask {
        platform.never()
    }

    /// `AppKit.NSEvent.EventTypeMask.leftMouseUp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "leftMouseUp"))]
    pub fn left_mouse_up(platform: Platform) -> NsEventEventTypeMask {
        platform.never()
    }

    /// `AppKit.NSEvent.EventTypeMask.rightMouseDown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rightMouseDown"))]
    pub fn right_mouse_down(platform: Platform) -> NsEventEventTypeMask {
        platform.never()
    }

    /// `AppKit.NSEvent.EventTypeMask.rightMouseUp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rightMouseUp"))]
    pub fn right_mouse_up(platform: Platform) -> NsEventEventTypeMask {
        platform.never()
    }

    /// `AppKit.NSEvent.EventTypeMask.mouseMoved`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "mouseMoved"))]
    pub fn mouse_moved(platform: Platform) -> NsEventEventTypeMask {
        platform.never()
    }

    /// `AppKit.NSEvent.EventTypeMask.leftMouseDragged`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "leftMouseDragged"))]
    pub fn left_mouse_dragged(platform: Platform) -> NsEventEventTypeMask {
        platform.never()
    }

    /// `AppKit.NSEvent.EventTypeMask.rightMouseDragged`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rightMouseDragged"))]
    pub fn right_mouse_dragged(platform: Platform) -> NsEventEventTypeMask {
        platform.never()
    }

    /// `AppKit.NSEvent.EventTypeMask.mouseEntered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "mouseEntered"))]
    pub fn mouse_entered(platform: Platform) -> NsEventEventTypeMask {
        platform.never()
    }

    /// `AppKit.NSEvent.EventTypeMask.mouseExited`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "mouseExited"))]
    pub fn mouse_exited(platform: Platform) -> NsEventEventTypeMask {
        platform.never()
    }
}
