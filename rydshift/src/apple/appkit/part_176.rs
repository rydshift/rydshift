// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsEvent {
    /// `AppKit.NSEvent.isEnteringProximity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnteringProximity"))]
    pub fn is_entering_proximity(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSEvent.coalescedTouches(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "coalescedTouches(for:)"))]
    pub fn coalesced_touches(&self, touch: &NsTouch) -> Vec<NsTouch> {
        let _ = touch;
        match self.absent {}
    }

    /// `AppKit.NSEvent.phase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "phase"))]
    pub fn phase(&self) -> NsEventPhase {
        match self.absent {}
    }

    /// `AppKit.NSEvent.stage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stage"))]
    pub fn stage(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSEvent.stageTransition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stageTransition"))]
    pub fn stage_transition(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSEvent.associatedEventsMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "associatedEventsMask"))]
    pub fn associated_events_mask(&self) -> NsEventEventTypeMask {
        match self.absent {}
    }

    /// `AppKit.NSEvent.pressureBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pressureBehavior"))]
    pub fn pressure_behavior(&self) -> NsEventPressureBehavior {
        match self.absent {}
    }

    /// `AppKit.NSEvent.isSwipeTrackingFromScrollEventsEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isSwipeTrackingFromScrollEventsEnabled")
    )]
    pub fn is_swipe_tracking_from_scroll_events_enabled(platform: Platform) -> bool {
        platform.never()
    }

    /// `AppKit.NSEvent.startPeriodicEvents(afterDelay:withPeriod:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "startPeriodicEvents(afterDelay:withPeriod:)")
    )]
    pub fn start_periodic_events(platform: Platform, delay: f64, period: f64) {
        let _ = (delay, period);
        platform.never()
    }

    /// `AppKit.NSEvent.stopPeriodicEvents()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "stopPeriodicEvents()"))]
    pub fn stop_periodic_events(platform: Platform) {
        platform.never()
    }
}

impl NsEvent {
    /// `AppKit.NSEvent.mouseLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "mouseLocation"))]
    pub fn mouse_location(platform: Platform) -> CgPoint {
        platform.never()
    }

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
    rydshift_tool::apple(raw = "AppKit.NSEvent.ButtonMask", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsEventButtonMask(pub usize);

impl std::ops::BitOr for NsEventButtonMask {
    type Output = NsEventButtonMask;

    fn bitor(self, other: NsEventButtonMask) -> NsEventButtonMask {
        NsEventButtonMask(self.0 | other.0)
    }
}

impl NsEventButtonMask {
    /// `AppKit.NSEvent.ButtonMask.penTip`.
    pub const PEN_TIP: NsEventButtonMask = NsEventButtonMask(1);

    /// `AppKit.NSEvent.ButtonMask.penLowerSide`.
    pub const PEN_LOWER_SIDE: NsEventButtonMask = NsEventButtonMask(2);

    /// `AppKit.NSEvent.ButtonMask.penUpperSide`.
    pub const PEN_UPPER_SIDE: NsEventButtonMask = NsEventButtonMask(4);
}

/// `AppKit.NSEvent.EventSubtype`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSEvent.EventSubtype"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsEventEventSubtype(pub i16);

impl NsEventEventSubtype {
    /// `AppKit.NSEvent.EventSubtype.windowExposed`.
    pub const WINDOW_EXPOSED: NsEventEventSubtype = NsEventEventSubtype(0);

    /// `AppKit.NSEvent.EventSubtype.applicationActivated`.
    pub const APPLICATION_ACTIVATED: NsEventEventSubtype = NsEventEventSubtype(1);

    /// `AppKit.NSEvent.EventSubtype.applicationDeactivated`.
    pub const APPLICATION_DEACTIVATED: NsEventEventSubtype = NsEventEventSubtype(2);

    /// `AppKit.NSEvent.EventSubtype.windowMoved`.
    pub const WINDOW_MOVED: NsEventEventSubtype = NsEventEventSubtype(4);

    /// `AppKit.NSEvent.EventSubtype.screenChanged`.
    pub const SCREEN_CHANGED: NsEventEventSubtype = NsEventEventSubtype(8);

    /// `AppKit.NSEvent.EventSubtype.touch`.
    pub const TOUCH: NsEventEventSubtype = NsEventEventSubtype(3);
}

/// `AppKit.NSEvent.EventType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSEvent.EventType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsEventEventType(pub usize);
