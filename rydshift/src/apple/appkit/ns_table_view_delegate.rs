// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTableViewDelegate`, which a type conforms to through an adapter: `AnyNsTableViewDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSTableViewDelegate"))]
pub trait NsTableViewDelegate: Sized + 'static {
    /// `AppKit.NSTableViewDelegate.control(_:didFailToFormatString:errorDescription:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "control(_:didFailToFormatString:errorDescription:)")
    )]
    fn control_did_fail_to_format_string_error_description(
        &self,
        main: MainThread,
        control: NsControl,
        string: String,
        error: Option<String>,
    ) -> bool {
        let _ = (control, string, error);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.control(_:didFailToValidatePartialString:errorDescription:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "control(_:didFailToValidatePartialString:errorDescription:)"
        )
    )]
    fn control_did_fail_to_validate_partial_string_error_description(
        &self,
        main: MainThread,
        control: NsControl,
        string: String,
        error: Option<String>,
    ) {
        let _ = (control, string, error);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.controlTextDidBeginEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidBeginEditing(_:)")
    )]
    fn control_text_did_begin_editing(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.controlTextDidChange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidChange(_:)")
    )]
    fn control_text_did_change(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.controlTextDidEndEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidEndEditing(_:)")
    )]
    fn control_text_did_end_editing(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.control(_:textShouldBeginEditing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "control(_:textShouldBeginEditing:)")
    )]
    fn control_text_should_begin_editing(
        &self,
        main: MainThread,
        control: NsControl,
        field_editor: NsText,
    ) -> bool {
        let _ = (control, field_editor);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.control(_:textShouldEndEditing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "control(_:textShouldEndEditing:)")
    )]
    fn control_text_should_end_editing(
        &self,
        main: MainThread,
        control: NsControl,
        field_editor: NsText,
    ) -> bool {
        let _ = (control, field_editor);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.selectionShouldChange(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "selectionShouldChange(in:)")
    )]
    fn selection_should_change(&self, main: MainThread, table_view: NsTableView) -> bool {
        let _ = table_view;
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableViewColumnDidMove(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableViewColumnDidMove(_:)")
    )]
    fn table_view_column_did_move(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableViewColumnDidResize(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableViewColumnDidResize(_:)")
    )]
    fn table_view_column_did_resize(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableView(_:dataCellFor:row:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:dataCellFor:row:)")
    )]
    fn table_view_data_cell_for_row(
        &self,
        main: MainThread,
        table_view: NsTableView,
        table_column: Option<NsTableColumn>,
        row: isize,
    ) -> Option<NsCell> {
        let _ = (table_view, table_column, row);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableView(_:didAdd:forRow:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:didAdd:forRow:)")
    )]
    fn table_view_did_add_for_row(
        &self,
        main: MainThread,
        table_view: NsTableView,
        row_view: NsTableRowView,
        row: isize,
    ) {
        let _ = (table_view, row_view, row);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableView(_:didClick:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "tableView(_:didClick:)"))]
    fn table_view_did_click(
        &self,
        main: MainThread,
        table_view: NsTableView,
        table_column: NsTableColumn,
    ) {
        let _ = (table_view, table_column);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableView(_:didDrag:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "tableView(_:didDrag:)"))]
    fn table_view_did_drag(
        &self,
        main: MainThread,
        table_view: NsTableView,
        table_column: NsTableColumn,
    ) {
        let _ = (table_view, table_column);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableView(_:didRemove:forRow:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:didRemove:forRow:)")
    )]
    fn table_view_did_remove_for_row(
        &self,
        main: MainThread,
        table_view: NsTableView,
        row_view: NsTableRowView,
        row: isize,
    ) {
        let _ = (table_view, row_view, row);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableView(_:isGroupRow:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:isGroupRow:)")
    )]
    fn table_view_is_group_row(
        &self,
        main: MainThread,
        table_view: NsTableView,
        row: isize,
    ) -> bool {
        let _ = (table_view, row);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableView(_:mouseDownInHeaderOf:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:mouseDownInHeaderOf:)")
    )]
    fn table_view_mouse_down_in_header_of(
        &self,
        main: MainThread,
        table_view: NsTableView,
        table_column: NsTableColumn,
    ) {
        let _ = (table_view, table_column);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableView(_:nextTypeSelectMatchFromRow:toRow:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:nextTypeSelectMatchFromRow:toRow:for:)")
    )]
    fn table_view_next_type_select_match_from_row_to_row_for(
        &self,
        main: MainThread,
        table_view: NsTableView,
        start_row: isize,
        end_row: isize,
        search_string: String,
    ) -> isize {
        let _ = (table_view, start_row, end_row, search_string);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableView(_:rowActionsForRow:edge:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:rowActionsForRow:edge:)")
    )]
    fn table_view_row_actions_for_row_edge(
        &self,
        main: MainThread,
        table_view: NsTableView,
        row: isize,
        edge: NsTableViewRowActionEdge,
    ) -> Vec<NsTableViewRowAction> {
        let _ = (table_view, row, edge);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableView(_:rowViewForRow:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:rowViewForRow:)")
    )]
    fn table_view_row_view_for_row(
        &self,
        main: MainThread,
        table_view: NsTableView,
        row: isize,
    ) -> Option<NsTableRowView> {
        let _ = (table_view, row);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableViewSelectionDidChange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableViewSelectionDidChange(_:)")
    )]
    fn table_view_selection_did_change(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableView(_:selectionIndexesForProposedSelection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:selectionIndexesForProposedSelection:)")
    )]
    fn table_view_selection_indexes_for_proposed_selection(
        &self,
        main: MainThread,
        table_view: NsTableView,
        proposed_selection_indexes: IndexSet,
    ) -> IndexSet {
        let _ = (table_view, proposed_selection_indexes);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableViewSelectionIsChanging(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableViewSelectionIsChanging(_:)")
    )]
    fn table_view_selection_is_changing(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableView(_:shouldEdit:row:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:shouldEdit:row:)")
    )]
    fn table_view_should_edit_row(
        &self,
        main: MainThread,
        table_view: NsTableView,
        table_column: Option<NsTableColumn>,
        row: isize,
    ) -> bool {
        let _ = (table_view, table_column, row);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableView(_:shouldReorderColumn:toColumn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:shouldReorderColumn:toColumn:)")
    )]
    fn table_view_should_reorder_column_to_column(
        &self,
        main: MainThread,
        table_view: NsTableView,
        column_index: isize,
        new_column_index: isize,
    ) -> bool {
        let _ = (table_view, column_index, new_column_index);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableView(_:shouldSelect:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:shouldSelect:)")
    )]
    fn table_view_should_select(
        &self,
        main: MainThread,
        table_view: NsTableView,
        table_column: Option<NsTableColumn>,
    ) -> bool {
        let _ = (table_view, table_column);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableView(_:shouldSelectRow:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:shouldSelectRow:)")
    )]
    fn table_view_should_select_row(
        &self,
        main: MainThread,
        table_view: NsTableView,
        row: isize,
    ) -> bool {
        let _ = (table_view, row);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableView(_:shouldShowCellExpansionFor:row:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:shouldShowCellExpansionFor:row:)")
    )]
    fn table_view_should_show_cell_expansion_for_row(
        &self,
        main: MainThread,
        table_view: NsTableView,
        table_column: Option<NsTableColumn>,
        row: isize,
    ) -> bool {
        let _ = (table_view, table_column, row);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableView(_:shouldTrackCell:for:row:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:shouldTrackCell:for:row:)")
    )]
    fn table_view_should_track_cell_for_row(
        &self,
        main: MainThread,
        table_view: NsTableView,
        cell: NsCell,
        table_column: Option<NsTableColumn>,
        row: isize,
    ) -> bool {
        let _ = (table_view, cell, table_column, row);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableView(_:shouldTypeSelectFor:withCurrentSearch:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:shouldTypeSelectFor:withCurrentSearch:)")
    )]
    fn table_view_should_type_select_for_with_current_search(
        &self,
        main: MainThread,
        table_view: NsTableView,
        event: NsEvent,
        search_string: Option<String>,
    ) -> bool {
        let _ = (table_view, event, search_string);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableView(_:typeSelectStringFor:row:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:typeSelectStringFor:row:)")
    )]
    fn table_view_type_select_string_for_row(
        &self,
        main: MainThread,
        table_view: NsTableView,
        table_column: Option<NsTableColumn>,
        row: isize,
    ) -> Option<String> {
        let _ = (table_view, table_column, row);
        main.never()
    }

    /// `AppKit.NSTableViewDelegate.tableView(_:viewFor:row:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:viewFor:row:)")
    )]
    fn table_view_view_for_row(
        &self,
        main: MainThread,
        table_view: NsTableView,
        table_column: Option<NsTableColumn>,
        row: isize,
    ) -> Option<NsView> {
        let _ = (table_view, table_column, row);
        main.never()
    }
}
