// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTableView {
    /// `AppKit.NSTableView.accessibilityRows()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityRows()"))]
    pub fn accessibility_rows(&self) -> Option<Vec<AnyNsAccessibilityRow>> {
        match self.absent {}
    }

    /// `AppKit.NSTableView.accessibilitySelectedRows()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilitySelectedRows()"))]
    pub fn accessibility_selected_rows(&self) -> Option<Vec<AnyNsAccessibilityRow>> {
        match self.absent {}
    }

    /// `AppKit.NSTableView.setAccessibilitySelectedRows(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySelectedRows(_:)")
    )]
    pub fn set_accessibility_selected_rows(&self, selected_rows: &[&AnyNsAccessibilityRow]) {
        let _ = selected_rows;
        match self.absent {}
    }

    /// `AppKit.NSTableView.accessibilityVisibleRows()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityVisibleRows()"))]
    pub fn accessibility_visible_rows(&self) -> Option<Vec<AnyNsAccessibilityRow>> {
        match self.absent {}
    }

    /// `AppKit.NSTableView.draggingSession(_:sourceOperationMaskFor:)`.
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

    /// `AppKit.NSTableView.draggingSession(_:willBeginAt:)`.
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

    /// `AppKit.NSTableView.draggingSession(_:movedTo:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draggingSession(_:movedTo:)"))]
    pub fn dragging_session_moved_to(&self, session: &NsDraggingSession, screen_point: CgPoint) {
        let _ = (session, screen_point);
        match self.absent {}
    }

    /// `AppKit.NSTableView.draggingSession(_:endedAt:operation:)`.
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

    /// `AppKit.NSTableView.ignoreModifierKeys(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "ignoreModifierKeys(for:)"))]
    pub fn ignore_modifier_keys(&self, session: &NsDraggingSession) -> bool {
        let _ = session;
        match self.absent {}
    }

    /// `AppKit.NSTableView.textShouldBeginEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textShouldBeginEditing(_:)"))]
    pub fn text_should_begin_editing(&self, text_object: &NsText) -> bool {
        let _ = text_object;
        match self.absent {}
    }
}

impl NsTableView {
    /// `AppKit.NSTableView.textShouldEndEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textShouldEndEditing(_:)"))]
    pub fn text_should_end_editing(&self, text_object: &NsText) -> bool {
        let _ = text_object;
        match self.absent {}
    }

    /// `AppKit.NSTableView.textDidBeginEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textDidBeginEditing(_:)"))]
    pub fn text_did_begin_editing(&self, notification: &Notification) {
        let _ = notification;
        match self.absent {}
    }

    /// `AppKit.NSTableView.textDidEndEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textDidEndEditing(_:)"))]
    pub fn text_did_end_editing(&self, notification: &Notification) {
        let _ = notification;
        match self.absent {}
    }

    /// `AppKit.NSTableView.textDidChange(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textDidChange(_:)"))]
    pub fn text_did_change(&self, notification: &Notification) {
        let _ = notification;
        match self.absent {}
    }

    /// `AppKit.NSTableView.textView(_:clickedOnLink:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textView(_:clickedOnLink:at:)")
    )]
    pub fn text_view_clicked_on_link_at(
        &self,
        text_view: &NsTextView,
        link: &NsObject,
        char_index: isize,
    ) -> bool {
        let _ = (text_view, link, char_index);
        match self.absent {}
    }

    /// `AppKit.NSTableView.textView(_:clickedOn:in:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textView(_:clickedOn:in:at:)")
    )]
    pub fn text_view_clicked_on_in_at(
        &self,
        text_view: &NsTextView,
        cell: &AnyNsTextAttachmentCellProtocol,
        cell_frame: CgRect,
        char_index: isize,
    ) {
        let _ = (text_view, cell, cell_frame, char_index);
        match self.absent {}
    }

    /// `AppKit.NSTableView.textView(_:doubleClickedOn:in:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textView(_:doubleClickedOn:in:at:)")
    )]
    pub fn text_view_double_clicked_on_in_at(
        &self,
        text_view: &NsTextView,
        cell: &AnyNsTextAttachmentCellProtocol,
        cell_frame: CgRect,
        char_index: isize,
    ) {
        let _ = (text_view, cell, cell_frame, char_index);
        match self.absent {}
    }

    /// `AppKit.NSTableView.textView(_:draggedCell:in:event:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textView(_:draggedCell:in:event:at:)")
    )]
    pub fn text_view_dragged_cell_in_event_at(
        &self,
        view: &NsTextView,
        cell: &AnyNsTextAttachmentCellProtocol,
        rect: CgRect,
        event: &NsEvent,
        char_index: isize,
    ) {
        let _ = (view, cell, rect, event, char_index);
        match self.absent {}
    }

    /// `AppKit.NSTableView.textView(_:writablePasteboardTypesFor:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textView(_:writablePasteboardTypesFor:at:)")
    )]
    pub fn text_view_writable_pasteboard_types_for_at(
        &self,
        view: &NsTextView,
        cell: &AnyNsTextAttachmentCellProtocol,
        char_index: isize,
    ) -> Vec<NsPasteboardPasteboardType> {
        let _ = (view, cell, char_index);
        match self.absent {}
    }

    /// `AppKit.NSTableView.textView(_:write:at:to:type:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textView(_:write:at:to:type:)")
    )]
    pub fn text_view_write_at_to_type(
        &self,
        view: &NsTextView,
        cell: &AnyNsTextAttachmentCellProtocol,
        char_index: isize,
        pboard: &NsPasteboard,
        type_: &NsPasteboardPasteboardType,
    ) -> bool {
        let _ = (view, cell, char_index, pboard, type_);
        match self.absent {}
    }
}
