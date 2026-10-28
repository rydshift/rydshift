// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsResponder {
    /// `AppKit.NSResponder.updateUserActivityState(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateUserActivityState(_:)"))]
    pub fn update_user_activity_state(&self, user_activity: &NsUserActivity) {
        let _ = user_activity;
        match self.absent {}
    }

    /// `AppKit.NSResponder.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsResponder {
        main.never()
    }

    /// `AppKit.NSResponder.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsResponder> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSResponder.nextResponder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nextResponder"))]
    pub fn next_responder(&self) -> Option<NsResponder> {
        match self.absent {}
    }

    /// Sets `AppKit.NSResponder.nextResponder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nextResponder", set))]
    pub fn set_next_responder(&self, value: Option<&NsResponder>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSResponder.performKeyEquivalent(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performKeyEquivalent(with:)"))]
    pub fn perform_key_equivalent(&self, event: &NsEvent) -> bool {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.mouseDown(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mouseDown(with:)"))]
    pub fn mouse_down(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.rightMouseDown(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rightMouseDown(with:)"))]
    pub fn right_mouse_down(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.otherMouseDown(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "otherMouseDown(with:)"))]
    pub fn other_mouse_down(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.mouseUp(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mouseUp(with:)"))]
    pub fn mouse_up(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }
}

impl NsResponder {
    /// `AppKit.NSResponder.rightMouseUp(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rightMouseUp(with:)"))]
    pub fn right_mouse_up(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.otherMouseUp(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "otherMouseUp(with:)"))]
    pub fn other_mouse_up(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.mouseMoved(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mouseMoved(with:)"))]
    pub fn mouse_moved(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.mouseDragged(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mouseDragged(with:)"))]
    pub fn mouse_dragged(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.mouseCancelled(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "mouseCancelled(with:)", available = "macOS 26.0")
    )]
    pub fn mouse_cancelled(&self, since: SinceMacos26_0, event: &NsEvent) {
        let _ = (since, event);
        match self.absent {}
    }

    /// `AppKit.NSResponder.scrollWheel(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollWheel(with:)"))]
    pub fn scroll_wheel(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.rightMouseDragged(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rightMouseDragged(with:)"))]
    pub fn right_mouse_dragged(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.otherMouseDragged(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "otherMouseDragged(with:)"))]
    pub fn other_mouse_dragged(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.mouseEntered(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mouseEntered(with:)"))]
    pub fn mouse_entered(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.mouseExited(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mouseExited(with:)"))]
    pub fn mouse_exited(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }
}

impl NsResponder {
    /// `AppKit.NSResponder.keyDown(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "keyDown(with:)"))]
    pub fn key_down(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.keyUp(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "keyUp(with:)"))]
    pub fn key_up(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.flagsChanged(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "flagsChanged(with:)"))]
    pub fn flags_changed(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.tabletPoint(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tabletPoint(with:)"))]
    pub fn tablet_point(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.tabletProximity(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tabletProximity(with:)"))]
    pub fn tablet_proximity(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.cursorUpdate(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cursorUpdate(with:)"))]
    pub fn cursor_update(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.magnify(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "magnify(with:)"))]
    pub fn magnify(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.rotate(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rotate(with:)"))]
    pub fn rotate(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.swipe(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "swipe(with:)"))]
    pub fn swipe(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.beginGesture(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginGesture(with:)"))]
    pub fn begin_gesture(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }
}
