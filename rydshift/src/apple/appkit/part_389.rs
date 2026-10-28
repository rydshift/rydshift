// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTableView {
    /// `AppKit.NSTableView.register(_:forIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "register(_:forIdentifier:)"))]
    pub fn register(&self, nib: Option<&NsNib>, identifier: &NsUserInterfaceItemIdentifier) {
        let _ = (nib, identifier);
        match self.absent {}
    }

    /// `AppKit.NSTableView.didAdd(_:forRow:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didAdd(_:forRow:)"))]
    pub fn did_add(&self, row_view: &NsTableRowView, row: isize) {
        let _ = (row_view, row);
        match self.absent {}
    }

    /// `AppKit.NSTableView.didRemove(_:forRow:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didRemove(_:forRow:)"))]
    pub fn did_remove(&self, row_view: &NsTableRowView, row: isize) {
        let _ = (row_view, row);
        match self.absent {}
    }

    /// `AppKit.NSTableView.usesStaticContents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesStaticContents"))]
    pub fn uses_static_contents(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.usesStaticContents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesStaticContents", set))]
    pub fn set_uses_static_contents(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.userInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "userInterfaceLayoutDirection")
    )]
    pub fn user_interface_layout_direction(&self) -> NsUserInterfaceLayoutDirection {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.userInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "userInterfaceLayoutDirection", set)
    )]
    pub fn set_user_interface_layout_direction(&self, value: NsUserInterfaceLayoutDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.usesAutomaticRowHeights`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesAutomaticRowHeights"))]
    pub fn uses_automatic_row_heights(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.usesAutomaticRowHeights`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesAutomaticRowHeights", set)
    )]
    pub fn set_uses_automatic_row_heights(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.selectionDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectionDidChangeNotification")
    )]
    pub fn selection_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }
}

impl NsTableView {
    /// `AppKit.NSTableView.columnDidMoveNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "columnDidMoveNotification")
    )]
    pub fn column_did_move_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSTableView.columnDidResizeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "columnDidResizeNotification")
    )]
    pub fn column_did_resize_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSTableView.selectionIsChangingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectionIsChangingNotification")
    )]
    pub fn selection_is_changing_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSTableView.rowViewIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rowViewIdentifier"))]
    pub fn row_view_identifier(main: MainThread) -> NsUserInterfaceItemIdentifier {
        main.never()
    }

    /// `AppKit.NSTableView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTableView {
        main.never()
    }

    /// `AppKit.NSTableView.accessibilityLabel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLabel()"))]
    pub fn accessibility_label(&self) -> Option<String> {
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
        operation: &NsDragOperation,
    ) {
        let _ = (session, screen_point, operation);
        match self.absent {}
    }
}
