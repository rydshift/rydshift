// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTableViewDelegate`, which a type conforms to through an adapter: `AnyNsTableViewDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSTableViewDelegate"))]
pub trait NsTableViewDelegate: Sized + 'static {
    optional_requirement!("control(_:didFailToFormatString:errorDescription:)" fn control_did_fail_to_format_string_error_description(&self, main: MainThread, control: NsControl, string: String, error: Option<String>) -> bool);
    optional_requirement!("control(_:didFailToValidatePartialString:errorDescription:)" fn control_did_fail_to_validate_partial_string_error_description(&self, main: MainThread, control: NsControl, string: String, error: Option<String>));
    optional_requirement!("controlTextDidBeginEditing(_:)" fn control_text_did_begin_editing(&self, main: MainThread, obj: Notification));
    optional_requirement!("controlTextDidChange(_:)" fn control_text_did_change(&self, main: MainThread, obj: Notification));
    optional_requirement!("controlTextDidEndEditing(_:)" fn control_text_did_end_editing(&self, main: MainThread, obj: Notification));
    optional_requirement!("control(_:textShouldBeginEditing:)" fn control_text_should_begin_editing(&self, main: MainThread, control: NsControl, field_editor: NsText) -> bool);
    optional_requirement!("control(_:textShouldEndEditing:)" fn control_text_should_end_editing(&self, main: MainThread, control: NsControl, field_editor: NsText) -> bool);
    optional_requirement!("selectionShouldChange(in:)" fn selection_should_change(&self, main: MainThread, table_view: NsTableView) -> bool);
    optional_requirement!("tableViewColumnDidMove(_:)" fn table_view_column_did_move(&self, main: MainThread, notification: Notification));
    optional_requirement!("tableViewColumnDidResize(_:)" fn table_view_column_did_resize(&self, main: MainThread, notification: Notification));
    optional_requirement!("tableView(_:dataCellFor:row:)" fn table_view_data_cell_for_row(&self, main: MainThread, table_view: NsTableView, table_column: Option<NsTableColumn>, row: isize) -> Option<NsCell>);
    optional_requirement!("tableView(_:didAdd:forRow:)" fn table_view_did_add_for_row(&self, main: MainThread, table_view: NsTableView, row_view: NsTableRowView, row: isize));
    optional_requirement!("tableView(_:didClick:)" fn table_view_did_click(&self, main: MainThread, table_view: NsTableView, table_column: NsTableColumn));
    optional_requirement!("tableView(_:didDrag:)" fn table_view_did_drag(&self, main: MainThread, table_view: NsTableView, table_column: NsTableColumn));
    optional_requirement!("tableView(_:didRemove:forRow:)" fn table_view_did_remove_for_row(&self, main: MainThread, table_view: NsTableView, row_view: NsTableRowView, row: isize));
    optional_requirement!("tableView(_:isGroupRow:)" fn table_view_is_group_row(&self, main: MainThread, table_view: NsTableView, row: isize) -> bool);
    optional_requirement!("tableView(_:mouseDownInHeaderOf:)" fn table_view_mouse_down_in_header_of(&self, main: MainThread, table_view: NsTableView, table_column: NsTableColumn));
    optional_requirement!("tableView(_:nextTypeSelectMatchFromRow:toRow:for:)" fn table_view_next_type_select_match_from_row_to_row_for(&self, main: MainThread, table_view: NsTableView, start_row: isize, end_row: isize, search_string: String) -> isize);
    optional_requirement!("tableView(_:rowActionsForRow:edge:)" fn table_view_row_actions_for_row_edge(&self, main: MainThread, table_view: NsTableView, row: isize, edge: NsTableViewRowActionEdge) -> Vec<NsTableViewRowAction>);
    optional_requirement!("tableView(_:rowViewForRow:)" fn table_view_row_view_for_row(&self, main: MainThread, table_view: NsTableView, row: isize) -> Option<NsTableRowView>);
    optional_requirement!("tableViewSelectionDidChange(_:)" fn table_view_selection_did_change(&self, main: MainThread, notification: Notification));
    optional_requirement!("tableView(_:selectionIndexesForProposedSelection:)" fn table_view_selection_indexes_for_proposed_selection(&self, main: MainThread, table_view: NsTableView, proposed_selection_indexes: IndexSet) -> IndexSet);
    optional_requirement!("tableViewSelectionIsChanging(_:)" fn table_view_selection_is_changing(&self, main: MainThread, notification: Notification));
    optional_requirement!("tableView(_:shouldEdit:row:)" fn table_view_should_edit_row(&self, main: MainThread, table_view: NsTableView, table_column: Option<NsTableColumn>, row: isize) -> bool);
    optional_requirement!("tableView(_:shouldReorderColumn:toColumn:)" fn table_view_should_reorder_column_to_column(&self, main: MainThread, table_view: NsTableView, column_index: isize, new_column_index: isize) -> bool);
    optional_requirement!("tableView(_:shouldSelect:)" fn table_view_should_select(&self, main: MainThread, table_view: NsTableView, table_column: Option<NsTableColumn>) -> bool);
    optional_requirement!("tableView(_:shouldSelectRow:)" fn table_view_should_select_row(&self, main: MainThread, table_view: NsTableView, row: isize) -> bool);
    optional_requirement!("tableView(_:shouldShowCellExpansionFor:row:)" fn table_view_should_show_cell_expansion_for_row(&self, main: MainThread, table_view: NsTableView, table_column: Option<NsTableColumn>, row: isize) -> bool);
    optional_requirement!("tableView(_:shouldTrackCell:for:row:)" fn table_view_should_track_cell_for_row(&self, main: MainThread, table_view: NsTableView, cell: NsCell, table_column: Option<NsTableColumn>, row: isize) -> bool);
    optional_requirement!("tableView(_:shouldTypeSelectFor:withCurrentSearch:)" fn table_view_should_type_select_for_with_current_search(&self, main: MainThread, table_view: NsTableView, event: NsEvent, search_string: Option<String>) -> bool);
    optional_requirement!("tableView(_:typeSelectStringFor:row:)" fn table_view_type_select_string_for_row(&self, main: MainThread, table_view: NsTableView, table_column: Option<NsTableColumn>, row: isize) -> Option<String>);
    optional_requirement!("tableView(_:viewFor:row:)" fn table_view_view_for_row(&self, main: MainThread, table_view: NsTableView, table_column: Option<NsTableColumn>, row: isize) -> Option<NsView>);
}

/// `AppKit.NSTableView.DraggingDestinationFeedbackStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTableView.DraggingDestinationFeedbackStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTableViewDraggingDestinationFeedbackStyle(pub isize);

impl NsTableViewDraggingDestinationFeedbackStyle {
    /// `AppKit.NSTableView.DraggingDestinationFeedbackStyle.none`.
    pub const NONE: NsTableViewDraggingDestinationFeedbackStyle =
        NsTableViewDraggingDestinationFeedbackStyle(-1);

    /// `AppKit.NSTableView.DraggingDestinationFeedbackStyle.regular`.
    pub const REGULAR: NsTableViewDraggingDestinationFeedbackStyle =
        NsTableViewDraggingDestinationFeedbackStyle(0);

    /// `AppKit.NSTableView.DraggingDestinationFeedbackStyle.sourceList`.
    pub const SOURCE_LIST: NsTableViewDraggingDestinationFeedbackStyle =
        NsTableViewDraggingDestinationFeedbackStyle(1);

    /// `AppKit.NSTableView.DraggingDestinationFeedbackStyle.gap`.
    pub const GAP: NsTableViewDraggingDestinationFeedbackStyle =
        NsTableViewDraggingDestinationFeedbackStyle(2);
}

/// `AppKit.NSTableView.DropOperation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTableView.DropOperation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTableViewDropOperation(pub usize);

impl NsTableViewDropOperation {
    /// `AppKit.NSTableView.DropOperation.on`.
    pub const ON: NsTableViewDropOperation = NsTableViewDropOperation(0);

    /// `AppKit.NSTableView.DropOperation.above`.
    pub const ABOVE: NsTableViewDropOperation = NsTableViewDropOperation(1);
}
