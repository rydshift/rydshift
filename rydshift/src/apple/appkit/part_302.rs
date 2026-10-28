// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsResponder {
    /// `AppKit.NSResponder.endGesture(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endGesture(with:)"))]
    pub fn end_gesture(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.smartMagnify(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "smartMagnify(with:)"))]
    pub fn smart_magnify(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.changeMode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "changeMode(with:)"))]
    pub fn change_mode(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.touchesBegan(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "touchesBegan(with:)"))]
    pub fn touches_began(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.touchesMoved(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "touchesMoved(with:)"))]
    pub fn touches_moved(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.touchesEnded(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "touchesEnded(with:)"))]
    pub fn touches_ended(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.touchesCancelled(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "touchesCancelled(with:)"))]
    pub fn touches_cancelled(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.quickLook(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "quickLook(with:)"))]
    pub fn quick_look(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.pressureChange(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pressureChange(with:)"))]
    pub fn pressure_change(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSResponder.contextMenuKeyDown(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contextMenuKeyDown(_:)"))]
    pub fn context_menu_key_down(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }
}

impl NsResponder {
    /// `AppKit.NSResponder.acceptsFirstResponder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "acceptsFirstResponder"))]
    pub fn accepts_first_responder(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSResponder.becomeFirstResponder()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "becomeFirstResponder()"))]
    pub fn become_first_responder(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSResponder.resignFirstResponder()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resignFirstResponder()"))]
    pub fn resign_first_responder(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSResponder.interpretKeyEvents(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "interpretKeyEvents(_:)"))]
    pub fn interpret_key_events(&self, event_array: &[&NsEvent]) {
        let _ = event_array;
        match self.absent {}
    }

    /// `AppKit.NSResponder.flushBufferedKeyEvents()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "flushBufferedKeyEvents()"))]
    pub fn flush_buffered_key_events(&self) {
        match self.absent {}
    }

    /// `AppKit.NSResponder.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu"))]
    pub fn menu(&self) -> Option<NsMenu> {
        match self.absent {}
    }

    /// Sets `AppKit.NSResponder.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu", set))]
    pub fn set_menu(&self, value: Option<&NsMenu>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSResponder.showContextHelp(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "showContextHelp(_:)"))]
    pub fn show_context_help(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.helpRequested(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "helpRequested(_:)"))]
    pub fn help_requested(&self, event_ptr: &NsEvent) {
        let _ = event_ptr;
        match self.absent {}
    }

    /// `AppKit.NSResponder.shouldBeTreatedAsInkEvent(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "shouldBeTreatedAsInkEvent(_:)")
    )]
    pub fn should_be_treated_as_ink_event(&self, event: &NsEvent) -> bool {
        let _ = event;
        match self.absent {}
    }
}
