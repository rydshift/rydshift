// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsEvent {
    /// `AppKit.NSEvent.tangentialPressure`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tangentialPressure"))]
    pub fn tangential_pressure(&self) -> f32 {
        match self.absent {}
    }

    /// `AppKit.NSEvent.vendorID`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "vendorID"))]
    pub fn vendor_id(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSEvent.tabletID`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabletID"))]
    pub fn tablet_id(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSEvent.pointingDeviceID`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pointingDeviceID"))]
    pub fn pointing_device_id(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSEvent.systemTabletID`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "systemTabletID"))]
    pub fn system_tablet_id(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSEvent.vendorPointingDeviceType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "vendorPointingDeviceType"))]
    pub fn vendor_pointing_device_type(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSEvent.pointingDeviceSerialNumber`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "pointingDeviceSerialNumber")
    )]
    pub fn pointing_device_serial_number(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSEvent.uniqueID`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "uniqueID"))]
    pub fn unique_id(&self) -> u64 {
        match self.absent {}
    }

    /// `AppKit.NSEvent.capabilityMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "capabilityMask"))]
    pub fn capability_mask(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSEvent.pointingDeviceType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pointingDeviceType"))]
    pub fn pointing_device_type(&self) -> NsEventPointingDeviceType {
        match self.absent {}
    }
}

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
