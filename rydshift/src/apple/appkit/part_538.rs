// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindow {
    /// `AppKit.NSWindow.nextEvent(matching:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "nextEvent(matching:)"))]
    pub fn next_event_matching(&self, mask: NsEventEventTypeMask) -> Option<NsEvent> {
        let _ = mask;
        match self.absent {}
    }

    /// `AppKit.NSWindow.nextEvent(matching:until:inMode:dequeue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "nextEvent(matching:until:inMode:dequeue:)")
    )]
    pub fn next_event_matching_until_in_mode_dequeue(
        &self,
        mask: NsEventEventTypeMask,
        expiration: Option<&Date>,
        mode: &RunLoopMode,
        deq_flag: bool,
    ) -> Option<NsEvent> {
        let _ = (mask, expiration, mode, deq_flag);
        match self.absent {}
    }

    /// `AppKit.NSWindow.discardEvents(matching:before:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "discardEvents(matching:before:)")
    )]
    pub fn discard_events(&self, mask: NsEventEventTypeMask, last_event: Option<&NsEvent>) {
        let _ = (mask, last_event);
        match self.absent {}
    }

    /// `AppKit.NSWindow.postEvent(_:atStart:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "postEvent(_:atStart:)"))]
    pub fn post_event(&self, event: &NsEvent, flag: bool) {
        let _ = (event, flag);
        match self.absent {}
    }

    /// `AppKit.NSWindow.sendEvent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sendEvent(_:)"))]
    pub fn send_event(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSWindow.currentEvent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentEvent"))]
    pub fn current_event(&self) -> Option<NsEvent> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.acceptsMouseMovedEvents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "acceptsMouseMovedEvents"))]
    pub fn accepts_mouse_moved_events(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.acceptsMouseMovedEvents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "acceptsMouseMovedEvents", set)
    )]
    pub fn set_accepts_mouse_moved_events(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.ignoresMouseEvents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ignoresMouseEvents"))]
    pub fn ignores_mouse_events(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.ignoresMouseEvents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ignoresMouseEvents", set))]
    pub fn set_ignores_mouse_events(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.mouseLocationOutsideOfEventStream`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "mouseLocationOutsideOfEventStream")
    )]
    pub fn mouse_location_outside_of_event_stream(&self) -> CgPoint {
        match self.absent {}
    }

    /// `AppKit.NSWindow.disableCursorRects()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "disableCursorRects()"))]
    pub fn disable_cursor_rects(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.enableCursorRects()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "enableCursorRects()"))]
    pub fn enable_cursor_rects(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.discardCursorRects()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discardCursorRects()"))]
    pub fn discard_cursor_rects(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.areCursorRectsEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "areCursorRectsEnabled"))]
    pub fn are_cursor_rects_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.invalidateCursorRects(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateCursorRects(for:)"))]
    pub fn invalidate_cursor_rects(&self, view: &NsView) {
        let _ = view;
        match self.absent {}
    }

    /// `AppKit.NSWindow.resetCursorRects()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resetCursorRects()"))]
    pub fn reset_cursor_rects(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.beginDraggingSession(items:event:source:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "beginDraggingSession(items:event:source:)")
    )]
    pub fn begin_dragging_session(
        &self,
        items: &[&NsDraggingItem],
        event: &NsEvent,
        source: &AnyNsDraggingSource,
    ) -> NsDraggingSession {
        let _ = (items, event, source);
        match self.absent {}
    }

    /// `AppKit.NSWindow.registerForDraggedTypes(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "registerForDraggedTypes(_:)"))]
    pub fn register_for_dragged_types(&self, new_types: &[&NsPasteboardPasteboardType]) {
        let _ = new_types;
        match self.absent {}
    }

    /// `AppKit.NSWindow.unregisterDraggedTypes()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unregisterDraggedTypes()"))]
    pub fn unregister_dragged_types(&self) {
        match self.absent {}
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.didBecomeKeyNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didBecomeKeyNotification")
    )]
    pub fn did_become_key_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didBecomeMainNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didBecomeMainNotification")
    )]
    pub fn did_become_main_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didChangeScreenNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeScreenNotification")
    )]
    pub fn did_change_screen_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didDeminiaturizeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didDeminiaturizeNotification")
    )]
    pub fn did_deminiaturize_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didExposeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didExposeNotification")
    )]
    pub fn did_expose_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didMiniaturizeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didMiniaturizeNotification")
    )]
    pub fn did_miniaturize_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didMoveNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didMoveNotification")
    )]
    pub fn did_move_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didResignKeyNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didResignKeyNotification")
    )]
    pub fn did_resign_key_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didResignMainNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didResignMainNotification")
    )]
    pub fn did_resign_main_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didResizeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didResizeNotification")
    )]
    pub fn did_resize_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }
}
