// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsGestureRecognizer {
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

    /// `AppKit.NSGestureRecognizer.delaysRotationEvents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delaysRotationEvents"))]
    pub fn delays_rotation_events(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSGestureRecognizer.delaysRotationEvents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delaysRotationEvents", set))]
    pub fn set_delays_rotation_events(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsGestureRecognizer {
    /// `AppKit.NSGestureRecognizer.location(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "location(in:)"))]
    pub fn location(&self, view: Option<&NsView>) -> CgPoint {
        let _ = view;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.name`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "name", available = "macOS 26.0")
    )]
    pub fn name(&self, since: SinceMacos26_0) -> Option<String> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `AppKit.NSGestureRecognizer.name`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "name", set, available = "macOS 26.0")
    )]
    pub fn set_name(&self, since: SinceMacos26_0, value: Option<&str>) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.modifierFlags`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "modifierFlags", available = "macOS 26.0")
    )]
    pub fn modifier_flags(&self, since: SinceMacos26_0) -> NsEventModifierFlags {
        let _ = since;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.allowedTouchTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedTouchTypes"))]
    pub fn allowed_touch_types(&self) -> NsTouchTouchTypeMask {
        match self.absent {}
    }

    /// Sets `AppKit.NSGestureRecognizer.allowedTouchTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedTouchTypes", set))]
    pub fn set_allowed_touch_types(&self, value: &NsTouchTouchTypeMask) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.reset()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reset()"))]
    pub fn reset(&self) {
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.canPrevent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "canPrevent(_:)"))]
    pub fn can_prevent(&self, prevented_gesture_recognizer: &NsGestureRecognizer) -> bool {
        let _ = prevented_gesture_recognizer;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.canBePrevented(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "canBePrevented(by:)"))]
    pub fn can_be_prevented(&self, preventing_gesture_recognizer: &NsGestureRecognizer) -> bool {
        let _ = preventing_gesture_recognizer;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.shouldRequireFailure(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "shouldRequireFailure(of:)"))]
    pub fn should_require_failure(&self, other_gesture_recognizer: &NsGestureRecognizer) -> bool {
        let _ = other_gesture_recognizer;
        match self.absent {}
    }
}
