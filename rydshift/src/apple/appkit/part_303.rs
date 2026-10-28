// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsResponder {
    /// `AppKit.NSResponder.wantsScrollEventsForSwipeTracking(on:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "wantsScrollEventsForSwipeTracking(on:)")
    )]
    pub fn wants_scroll_events_for_swipe_tracking(&self, axis: NsEventGestureAxis) -> bool {
        let _ = axis;
        match self.absent {}
    }

    /// `AppKit.NSResponder.wantsForwardedScrollEvents(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "wantsForwardedScrollEvents(for:)")
    )]
    pub fn wants_forwarded_scroll_events(&self, axis: NsEventGestureAxis) -> bool {
        let _ = axis;
        match self.absent {}
    }

    /// `AppKit.NSResponder.undoManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "undoManager"))]
    pub fn undo_manager(&self) -> Option<UndoManager> {
        match self.absent {}
    }

    /// `AppKit.NSResponder.validateProposedFirstResponder(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "validateProposedFirstResponder(_:for:)")
    )]
    pub fn validate_proposed_first_responder(
        &self,
        responder: &NsResponder,
        event: Option<&NsEvent>,
    ) -> bool {
        let _ = (responder, event);
        match self.absent {}
    }

    /// `AppKit.NSResponder.performTextFinderAction(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performTextFinderAction(_:)"))]
    pub fn perform_text_finder_action(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.newWindowForTab(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "newWindowForTab(_:)"))]
    pub fn new_window_for_tab(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.showWritingTools(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "showWritingTools(_:)", available = "macOS 15.2")
    )]
    pub fn show_writing_tools(&self, since: SinceMacos15_2, sender: Option<&NsObject>) {
        let _ = (since, sender);
        match self.absent {}
    }

    /// `AppKit.NSResponder.insertText(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertText(_:)"))]
    pub fn insert_text(&self, insert_string: &NsObject) {
        let _ = insert_string;
        match self.absent {}
    }

    /// `AppKit.NSResponder.moveForward(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveForward(_:)"))]
    pub fn move_forward(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.moveRight(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveRight(_:)"))]
    pub fn move_right(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

impl NsResponder {
    /// `AppKit.NSResponder.moveBackward(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveBackward(_:)"))]
    pub fn move_backward(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.moveLeft(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveLeft(_:)"))]
    pub fn move_left(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.moveUp(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveUp(_:)"))]
    pub fn move_up(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.moveDown(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveDown(_:)"))]
    pub fn move_down(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.moveWordForward(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveWordForward(_:)"))]
    pub fn move_word_forward(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.moveWordBackward(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveWordBackward(_:)"))]
    pub fn move_word_backward(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.moveToBeginningOfLine(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveToBeginningOfLine(_:)"))]
    pub fn move_to_beginning_of_line(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.moveToEndOfLine(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveToEndOfLine(_:)"))]
    pub fn move_to_end_of_line(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.moveToBeginningOfParagraph(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "moveToBeginningOfParagraph(_:)")
    )]
    pub fn move_to_beginning_of_paragraph(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.moveToEndOfParagraph(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveToEndOfParagraph(_:)"))]
    pub fn move_to_end_of_paragraph(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}
