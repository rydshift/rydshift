// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsGestureRecognizer {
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

    /// `AppKit.NSGestureRecognizer.rightMouseDragged(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rightMouseDragged(with:)"))]
    pub fn right_mouse_dragged(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.otherMouseDragged(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "otherMouseDragged(with:)"))]
    pub fn other_mouse_dragged(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }
}

impl NsGestureRecognizer {
    /// `AppKit.NSGestureRecognizer.mouseCancelled(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "mouseCancelled(with:)", available = "macOS 26.0")
    )]
    pub fn mouse_cancelled(&self, since: SinceMacos26_0, event: &NsEvent) {
        let _ = (since, event);
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.keyDown(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "keyDown(with:)"))]
    pub fn key_down(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.keyUp(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "keyUp(with:)"))]
    pub fn key_up(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.flagsChanged(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "flagsChanged(with:)"))]
    pub fn flags_changed(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.tabletPoint(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tabletPoint(with:)"))]
    pub fn tablet_point(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.magnify(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "magnify(with:)"))]
    pub fn magnify(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.rotate(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rotate(with:)"))]
    pub fn rotate(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.pressureChange(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pressureChange(with:)"))]
    pub fn pressure_change(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.touchesBegan(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "touchesBegan(with:)"))]
    pub fn touches_began(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.touchesMoved(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "touchesMoved(with:)"))]
    pub fn touches_moved(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }
}

impl NsGestureRecognizer {
    /// `AppKit.NSGestureRecognizer.touchesEnded(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "touchesEnded(with:)"))]
    pub fn touches_ended(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.touchesCancelled(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "touchesCancelled(with:)"))]
    pub fn touches_cancelled(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsGestureRecognizer {
        main.never()
    }

    /// `AppKit.NSGestureRecognizer.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSGestureRecognizer.State`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSGestureRecognizer.State")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsGestureRecognizerState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "possible"))]
    Possible,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "began"))]
    Began,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "changed"))]
    Changed,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "ended"))]
    Ended,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cancelled"))]
    Cancelled,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "failed"))]
    Failed,
}
