// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsEvent {
    /// `AppKit.NSEvent.deltaX`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "deltaX"))]
    pub fn delta_x(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSEvent.deltaY`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "deltaY"))]
    pub fn delta_y(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSEvent.deltaZ`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "deltaZ"))]
    pub fn delta_z(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSEvent.hasPreciseScrollingDeltas`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasPreciseScrollingDeltas"))]
    pub fn has_precise_scrolling_deltas(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSEvent.scrollingDeltaX`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollingDeltaX"))]
    pub fn scrolling_delta_x(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSEvent.scrollingDeltaY`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollingDeltaY"))]
    pub fn scrolling_delta_y(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSEvent.momentumPhase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "momentumPhase"))]
    pub fn momentum_phase(&self) -> NsEventPhase {
        match self.absent {}
    }

    /// `AppKit.NSEvent.isDirectionInvertedFromDevice`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isDirectionInvertedFromDevice")
    )]
    pub fn is_direction_inverted_from_device(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSEvent.characters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "characters"))]
    pub fn characters(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSEvent.charactersIgnoringModifiers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "charactersIgnoringModifiers")
    )]
    pub fn characters_ignoring_modifiers(&self) -> Option<String> {
        match self.absent {}
    }
}

impl NsEvent {
    /// `AppKit.NSEvent.characters(byApplyingModifiers:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "characters(byApplyingModifiers:)")
    )]
    pub fn characters_by_applying_modifiers(
        &self,
        modifiers: NsEventModifierFlags,
    ) -> Option<String> {
        let _ = modifiers;
        match self.absent {}
    }

    /// `AppKit.NSEvent.isARepeat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isARepeat"))]
    pub fn is_a_repeat(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSEvent.keyCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyCode"))]
    pub fn key_code(&self) -> u16 {
        match self.absent {}
    }

    /// `AppKit.NSEvent.trackingNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trackingNumber"))]
    pub fn tracking_number(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSEvent.trackingArea`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trackingArea"))]
    pub fn tracking_area(&self) -> Option<NsTrackingArea> {
        match self.absent {}
    }

    /// `AppKit.NSEvent.subtype`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subtype"))]
    pub fn subtype(&self) -> NsEventEventSubtype {
        match self.absent {}
    }

    /// `AppKit.NSEvent.data1`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "data1"))]
    pub fn data1(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSEvent.data2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "data2"))]
    pub fn data2(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSEvent.cgEvent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cgEvent"))]
    pub fn cg_event(&self) -> Option<CgEvent> {
        match self.absent {}
    }

    /// `AppKit.NSEvent.init(cgEvent:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgEvent:)"))]
    pub fn with_cg_event(platform: Platform, cg_event: &CgEvent) -> Option<NsEvent> {
        let _ = cg_event;
        platform.never()
    }
}

impl NsEvent {
    /// `AppKit.NSEvent.isMouseCoalescingEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isMouseCoalescingEnabled")
    )]
    pub fn is_mouse_coalescing_enabled(platform: Platform) -> bool {
        platform.never()
    }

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
}
