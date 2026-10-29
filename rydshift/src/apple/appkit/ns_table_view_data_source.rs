// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTableViewDataSource`, which a type conforms to through an adapter: `AnyNsTableViewDataSource::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSTableViewDataSource")
)]
pub trait NsTableViewDataSource: Sized + 'static {
    /// `AppKit.NSTableViewDataSource.numberOfRows(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "numberOfRows(in:)"))]
    fn number_of_rows(&self, main: MainThread, table_view: NsTableView) -> isize {
        let _ = table_view;
        main.never()
    }

    /// `AppKit.NSTableViewDataSource.tableView(_:acceptDrop:row:dropOperation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:acceptDrop:row:dropOperation:)")
    )]
    fn table_view_accept_drop_row_drop_operation(
        &self,
        main: MainThread,
        table_view: NsTableView,
        info: AnyNsDraggingInfo,
        row: isize,
        drop_operation: NsTableViewDropOperation,
    ) -> bool {
        let _ = (table_view, info, row, drop_operation);
        main.never()
    }

    /// `AppKit.NSTableViewDataSource.tableView(_:draggingSession:endedAt:operation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:draggingSession:endedAt:operation:)")
    )]
    fn table_view_dragging_session_ended_at_operation(
        &self,
        main: MainThread,
        table_view: NsTableView,
        session: NsDraggingSession,
        screen_point: CgPoint,
        operation: NsDragOperation,
    ) {
        let _ = (table_view, session, screen_point, operation);
        main.never()
    }

    /// `AppKit.NSTableViewDataSource.tableView(_:draggingSession:willBeginAt:forRowIndexes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "tableView(_:draggingSession:willBeginAt:forRowIndexes:)"
        )
    )]
    fn table_view_dragging_session_will_begin_at_for_row_indexes(
        &self,
        main: MainThread,
        table_view: NsTableView,
        session: NsDraggingSession,
        screen_point: CgPoint,
        row_indexes: IndexSet,
    ) {
        let _ = (table_view, session, screen_point, row_indexes);
        main.never()
    }

    /// `AppKit.NSTableViewDataSource.tableView(_:pasteboardWriterForRow:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:pasteboardWriterForRow:)")
    )]
    fn table_view_pasteboard_writer_for_row(
        &self,
        main: MainThread,
        table_view: NsTableView,
        row: isize,
    ) -> Option<AnyNsPasteboardWriting> {
        let _ = (table_view, row);
        main.never()
    }

    /// `AppKit.NSTableViewDataSource.tableView(_:sortDescriptorsDidChange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:sortDescriptorsDidChange:)")
    )]
    fn table_view_sort_descriptors_did_change(
        &self,
        main: MainThread,
        table_view: NsTableView,
        old_descriptors: Vec<NsSortDescriptor>,
    ) {
        let _ = (table_view, old_descriptors);
        main.never()
    }

    /// `AppKit.NSTableViewDataSource.tableView(_:updateDraggingItemsForDrag:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:updateDraggingItemsForDrag:)")
    )]
    fn table_view_update_dragging_items_for_drag(
        &self,
        main: MainThread,
        table_view: NsTableView,
        dragging_info: AnyNsDraggingInfo,
    ) {
        let _ = (table_view, dragging_info);
        main.never()
    }

    /// `AppKit.NSTableViewDataSource.tableView(_:validateDrop:proposedRow:proposedDropOperation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "tableView(_:validateDrop:proposedRow:proposedDropOperation:)"
        )
    )]
    fn table_view_validate_drop_proposed_row_proposed_drop_operation(
        &self,
        main: MainThread,
        table_view: NsTableView,
        info: AnyNsDraggingInfo,
        row: isize,
        drop_operation: NsTableViewDropOperation,
    ) -> NsDragOperation {
        let _ = (table_view, info, row, drop_operation);
        main.never()
    }
}

/// `any AppKit.NSTableViewDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTableViewDelegate")
)]
pub struct AnyNsTableViewDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTableViewDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTableViewDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTableViewDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsTableViewDelegate {
    /// An object that conforms to `AppKit.NSTableViewDelegate` by `value`'s impl of `NsTableViewDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsTableViewDelegate>(main: MainThread, value: T) -> AnyNsTableViewDelegate {
        let _ = value;
        main.never()
    }
}
