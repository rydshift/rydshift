// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsGestureRecognizer {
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
    pub fn set_allowed_touch_types(&self, value: NsTouchTouchTypeMask) {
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
}

impl NsGestureRecognizer {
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

    /// `AppKit.NSGestureRecognizer.shouldBeRequiredToFail(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "shouldBeRequiredToFail(by:)"))]
    pub fn should_be_required_to_fail(
        &self,
        other_gesture_recognizer: &NsGestureRecognizer,
    ) -> bool {
        let _ = other_gesture_recognizer;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.mouseDown(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mouseDown(with:)"))]
    pub fn mouse_down(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.rightMouseDown(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rightMouseDown(with:)"))]
    pub fn right_mouse_down(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.otherMouseDown(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "otherMouseDown(with:)"))]
    pub fn other_mouse_down(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.mouseUp(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mouseUp(with:)"))]
    pub fn mouse_up(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.rightMouseUp(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rightMouseUp(with:)"))]
    pub fn right_mouse_up(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.otherMouseUp(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "otherMouseUp(with:)"))]
    pub fn other_mouse_up(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.mouseDragged(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mouseDragged(with:)"))]
    pub fn mouse_dragged(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }
}
