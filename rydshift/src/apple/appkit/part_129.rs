// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsEvent {
    /// Sets `AppKit.NSEvent.isMouseCoalescingEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isMouseCoalescingEnabled", set)
    )]
    pub fn set_is_mouse_coalescing_enabled(platform: Platform, value: bool) {
        let _ = value;
        platform.never()
    }

    /// `AppKit.NSEvent.magnification`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnification"))]
    pub fn magnification(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSEvent.deviceID`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "deviceID"))]
    pub fn device_id(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSEvent.rotation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rotation"))]
    pub fn rotation(&self) -> f32 {
        match self.absent {}
    }

    /// `AppKit.NSEvent.absoluteX`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "absoluteX"))]
    pub fn absolute_x(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSEvent.absoluteY`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "absoluteY"))]
    pub fn absolute_y(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSEvent.absoluteZ`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "absoluteZ"))]
    pub fn absolute_z(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSEvent.buttonMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonMask"))]
    pub fn button_mask(&self) -> NsEventButtonMask {
        match self.absent {}
    }

    /// `AppKit.NSEvent.tilt`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tilt"))]
    pub fn tilt(&self) -> CgPoint {
        match self.absent {}
    }

    /// `AppKit.NSEvent.tangentialPressure`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tangentialPressure"))]
    pub fn tangential_pressure(&self) -> f32 {
        match self.absent {}
    }
}

impl NsEvent {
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

    /// `AppKit.NSEvent.isEnteringProximity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnteringProximity"))]
    pub fn is_entering_proximity(&self) -> bool {
        match self.absent {}
    }
}

impl NsEvent {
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

    /// `AppKit.NSEvent.mouseLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "mouseLocation"))]
    pub fn mouse_location(platform: Platform) -> CgPoint {
        platform.never()
    }
}
