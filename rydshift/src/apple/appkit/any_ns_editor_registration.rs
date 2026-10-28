// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSEditorRegistration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSEditorRegistration")
)]
pub struct AnyNsEditorRegistration {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsEditorRegistration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsEditorRegistration {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsEditorRegistration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsEditorRegistration {
    /// An object that conforms to `AppKit.NSEditorRegistration` by `value`'s impl of `NsEditorRegistration`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsEditorRegistration>(main: MainThread, value: T) -> AnyNsEditorRegistration {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSEditorRegistration`, which a type conforms to through an adapter: `AnyNsEditorRegistration::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSEditorRegistration")
)]
pub trait NsEditorRegistration: Sized + 'static {
    optional_requirement!("objectDidBeginEditing(_:)" fn object_did_begin_editing(&self, main: MainThread, editor: AnyNsEditor));
    optional_requirement!("objectDidEndEditing(_:)" fn object_did_end_editing(&self, main: MainThread, editor: AnyNsEditor));
}

/// `AppKit.NSEvent`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSEvent"))]
pub struct NsEvent {
    pub(crate) absent: Absent,
}

impl Clone for NsEvent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsEvent {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSEvent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsEvent> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsEvent) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsEvent {
    /// `AppKit.NSEvent.specialKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "specialKey"))]
    pub fn special_key(&self) -> Option<NsEventSpecialKey> {
        match self.absent {}
    }

    /// `AppKit.NSEvent.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "type"))]
    pub fn type_(&self) -> NsEventEventType {
        match self.absent {}
    }

    /// `AppKit.NSEvent.timestamp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timestamp"))]
    pub fn timestamp(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSEvent.window`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "window"))]
    pub fn window(&self) -> Option<NsWindow> {
        match self.absent {}
    }

    /// `AppKit.NSEvent.windowNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windowNumber"))]
    pub fn window_number(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSEvent.clickCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clickCount"))]
    pub fn click_count(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSEvent.buttonNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonNumber"))]
    pub fn button_number(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSEvent.eventNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "eventNumber"))]
    pub fn event_number(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSEvent.pressure`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pressure"))]
    pub fn pressure(&self) -> f32 {
        match self.absent {}
    }

    /// `AppKit.NSEvent.locationInWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locationInWindow"))]
    pub fn location_in_window(&self) -> CgPoint {
        match self.absent {}
    }
}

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
