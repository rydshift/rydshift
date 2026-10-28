// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSGestureRecognizer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSGestureRecognizer", main_actor)
)]
pub struct NsGestureRecognizer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsGestureRecognizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsGestureRecognizer {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSGestureRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsGestureRecognizer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsGestureRecognizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsGestureRecognizer {
    /// `AppKit.NSGestureRecognizer.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsGestureRecognizer> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSGestureRecognizer.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state"))]
    pub fn state(&self) -> NsGestureRecognizerState {
        match self.absent {}
    }

    /// Sets `AppKit.NSGestureRecognizer.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state", set))]
    pub fn set_state(&self, value: NsGestureRecognizerState) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsGestureRecognizerDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSGestureRecognizer.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsGestureRecognizerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSGestureRecognizer.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.pressureConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pressureConfiguration"))]
    pub fn pressure_configuration(&self) -> NsPressureConfiguration {
        match self.absent {}
    }

    /// Sets `AppKit.NSGestureRecognizer.pressureConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "pressureConfiguration", set)
    )]
    pub fn set_pressure_configuration(&self, value: &NsPressureConfiguration) {
        let _ = value;
        match self.absent {}
    }
}

impl NsGestureRecognizer {
    /// `AppKit.NSGestureRecognizer.delaysPrimaryMouseButtonEvents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "delaysPrimaryMouseButtonEvents")
    )]
    pub fn delays_primary_mouse_button_events(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSGestureRecognizer.delaysPrimaryMouseButtonEvents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "delaysPrimaryMouseButtonEvents", set)
    )]
    pub fn set_delays_primary_mouse_button_events(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.delaysSecondaryMouseButtonEvents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "delaysSecondaryMouseButtonEvents")
    )]
    pub fn delays_secondary_mouse_button_events(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSGestureRecognizer.delaysSecondaryMouseButtonEvents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "delaysSecondaryMouseButtonEvents", set)
    )]
    pub fn set_delays_secondary_mouse_button_events(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.delaysOtherMouseButtonEvents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "delaysOtherMouseButtonEvents")
    )]
    pub fn delays_other_mouse_button_events(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSGestureRecognizer.delaysOtherMouseButtonEvents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "delaysOtherMouseButtonEvents", set)
    )]
    pub fn set_delays_other_mouse_button_events(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.delaysKeyEvents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delaysKeyEvents"))]
    pub fn delays_key_events(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSGestureRecognizer.delaysKeyEvents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delaysKeyEvents", set))]
    pub fn set_delays_key_events(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.delaysMagnificationEvents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delaysMagnificationEvents"))]
    pub fn delays_magnification_events(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSGestureRecognizer.delaysMagnificationEvents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "delaysMagnificationEvents", set)
    )]
    pub fn set_delays_magnification_events(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
