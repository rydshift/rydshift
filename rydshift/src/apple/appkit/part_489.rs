// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextView {
    /// `AppKit.NSTextView.scrollablePlainDocumentContentTextView()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "scrollablePlainDocumentContentTextView()")
    )]
    pub fn scrollable_plain_document_content_text_view(main: MainThread) -> NsScrollView {
        main.never()
    }

    /// `AppKit.NSTextView.drawTextHighlightBackground(for:origin:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawTextHighlightBackground(for:origin:)")
    )]
    pub fn draw_text_highlight_background(&self, text_range: &NsTextRange, origin: CgPoint) {
        let _ = (text_range, origin);
        match self.absent {}
    }

    /// `AppKit.NSTextView.highlight(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "highlight(_:)"))]
    pub fn highlight(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.willChangeNotifyingTextViewNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willChangeNotifyingTextViewNotification")
    )]
    pub fn will_change_notifying_text_view_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSTextView.didChangeSelectionNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeSelectionNotification")
    )]
    pub fn did_change_selection_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSTextView.didChangeTypingAttributesNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeTypingAttributesNotification")
    )]
    pub fn did_change_typing_attributes_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSTextView.willSwitchToNSLayoutManagerNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willSwitchToNSLayoutManagerNotification")
    )]
    pub fn will_switch_to_ns_layout_manager_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSTextView.didSwitchToNSLayoutManagerNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didSwitchToNSLayoutManagerNotification")
    )]
    pub fn did_switch_to_ns_layout_manager_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSTextView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTextView {
        main.never()
    }

    /// `AppKit.NSTextView.accessibilityString(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityString(for:)"))]
    pub fn accessibility_string(&self, range: NsRange) -> Option<String> {
        let _ = range;
        match self.absent {}
    }
}

impl NsTextView {
    /// `AppKit.NSTextView.accessibilityLine(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLine(for:)"))]
    pub fn accessibility_line(&self, index: isize) -> isize {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSTextView.accessibilityRange(forLine:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityRange(forLine:)")
    )]
    pub fn accessibility_range(&self, line_number: isize) -> NsRange {
        let _ = line_number;
        match self.absent {}
    }

    /// `AppKit.NSTextView.accessibilityFrame(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityFrame(for:)"))]
    pub fn accessibility_frame(&self, range: NsRange) -> CgRect {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSTextView.accessibilityValue()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityValue()"))]
    pub fn accessibility_value(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSTextView.accessibilityAttributedString(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityAttributedString(for:)")
    )]
    pub fn accessibility_attributed_string(&self, range: NsRange) -> Option<NsAttributedString> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSTextView.accessibilityVisibleCharacterRange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityVisibleCharacterRange()")
    )]
    pub fn accessibility_visible_character_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSTextView.draggingSession(_:sourceOperationMaskFor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "draggingSession(_:sourceOperationMaskFor:)")
    )]
    pub fn dragging_session_source_operation_mask_for(
        &self,
        session: &NsDraggingSession,
        context: NsDraggingContext,
    ) -> NsDragOperation {
        let _ = (session, context);
        match self.absent {}
    }

    /// `AppKit.NSTextView.draggingSession(_:willBeginAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "draggingSession(_:willBeginAt:)")
    )]
    pub fn dragging_session_will_begin_at(
        &self,
        session: &NsDraggingSession,
        screen_point: CgPoint,
    ) {
        let _ = (session, screen_point);
        match self.absent {}
    }

    /// `AppKit.NSTextView.draggingSession(_:movedTo:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draggingSession(_:movedTo:)"))]
    pub fn dragging_session_moved_to(&self, session: &NsDraggingSession, screen_point: CgPoint) {
        let _ = (session, screen_point);
        match self.absent {}
    }

    /// `AppKit.NSTextView.draggingSession(_:endedAt:operation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "draggingSession(_:endedAt:operation:)")
    )]
    pub fn dragging_session_ended_at_operation(
        &self,
        session: &NsDraggingSession,
        screen_point: CgPoint,
        operation: NsDragOperation,
    ) {
        let _ = (session, screen_point, operation);
        match self.absent {}
    }
}
