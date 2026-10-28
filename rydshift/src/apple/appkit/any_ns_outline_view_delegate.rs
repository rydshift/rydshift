// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSOutlineViewDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSOutlineViewDelegate")
)]
pub struct AnyNsOutlineViewDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsOutlineViewDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsOutlineViewDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsOutlineViewDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsOutlineViewDelegate {
    /// An object that conforms to `AppKit.NSOutlineViewDelegate` by `value`'s impl of `NsOutlineViewDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsOutlineViewDelegate>(main: MainThread, value: T) -> AnyNsOutlineViewDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSOutlineViewDelegate`, which a type conforms to through an adapter: `AnyNsOutlineViewDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSOutlineViewDelegate")
)]
pub trait NsOutlineViewDelegate: Sized + 'static {
    optional_requirement!("control(_:didFailToFormatString:errorDescription:)" fn control_did_fail_to_format_string_error_description(&self, main: MainThread, control: NsControl, string: String, error: Option<String>) -> bool);
    optional_requirement!("control(_:didFailToValidatePartialString:errorDescription:)" fn control_did_fail_to_validate_partial_string_error_description(&self, main: MainThread, control: NsControl, string: String, error: Option<String>));
    optional_requirement!("controlTextDidBeginEditing(_:)" fn control_text_did_begin_editing(&self, main: MainThread, obj: Notification));
    optional_requirement!("controlTextDidChange(_:)" fn control_text_did_change(&self, main: MainThread, obj: Notification));
    optional_requirement!("controlTextDidEndEditing(_:)" fn control_text_did_end_editing(&self, main: MainThread, obj: Notification));
    optional_requirement!("control(_:textShouldBeginEditing:)" fn control_text_should_begin_editing(&self, main: MainThread, control: NsControl, field_editor: NsText) -> bool);
    optional_requirement!("control(_:textShouldEndEditing:)" fn control_text_should_end_editing(&self, main: MainThread, control: NsControl, field_editor: NsText) -> bool);
    optional_requirement!("outlineViewColumnDidMove(_:)" fn outline_view_column_did_move(&self, main: MainThread, notification: Notification));
    optional_requirement!("outlineViewColumnDidResize(_:)" fn outline_view_column_did_resize(&self, main: MainThread, notification: Notification));
    optional_requirement!("outlineView(_:didAdd:forRow:)" fn outline_view_did_add_for_row(&self, main: MainThread, outline_view: NsOutlineView, row_view: NsTableRowView, row: isize));
    optional_requirement!("outlineView(_:didClick:)" fn outline_view_did_click(&self, main: MainThread, outline_view: NsOutlineView, table_column: NsTableColumn));
    optional_requirement!("outlineView(_:didDrag:)" fn outline_view_did_drag(&self, main: MainThread, outline_view: NsOutlineView, table_column: NsTableColumn));
    optional_requirement!("outlineView(_:didRemove:forRow:)" fn outline_view_did_remove_for_row(&self, main: MainThread, outline_view: NsOutlineView, row_view: NsTableRowView, row: isize));
    optional_requirement!("outlineViewItemDidCollapse(_:)" fn outline_view_item_did_collapse(&self, main: MainThread, notification: Notification));
    optional_requirement!("outlineViewItemDidExpand(_:)" fn outline_view_item_did_expand(&self, main: MainThread, notification: Notification));
    optional_requirement!("outlineViewItemWillCollapse(_:)" fn outline_view_item_will_collapse(&self, main: MainThread, notification: Notification));
    optional_requirement!("outlineViewItemWillExpand(_:)" fn outline_view_item_will_expand(&self, main: MainThread, notification: Notification));
    optional_requirement!("outlineView(_:mouseDownInHeaderOf:)" fn outline_view_mouse_down_in_header_of(&self, main: MainThread, outline_view: NsOutlineView, table_column: NsTableColumn));
    optional_requirement!("outlineViewSelectionDidChange(_:)" fn outline_view_selection_did_change(&self, main: MainThread, notification: Notification));
    optional_requirement!("outlineView(_:selectionIndexesForProposedSelection:)" fn outline_view_selection_indexes_for_proposed_selection(&self, main: MainThread, outline_view: NsOutlineView, proposed_selection_indexes: IndexSet) -> IndexSet);
    optional_requirement!("outlineViewSelectionIsChanging(_:)" fn outline_view_selection_is_changing(&self, main: MainThread, notification: Notification));
    optional_requirement!("outlineView(_:shouldReorderColumn:toColumn:)" fn outline_view_should_reorder_column_to_column(&self, main: MainThread, outline_view: NsOutlineView, column_index: isize, new_column_index: isize) -> bool);
    optional_requirement!("outlineView(_:shouldSelect:)" fn outline_view_should_select(&self, main: MainThread, outline_view: NsOutlineView, table_column: Option<NsTableColumn>) -> bool);
    optional_requirement!("outlineView(_:shouldTypeSelectFor:withCurrentSearch:)" fn outline_view_should_type_select_for_with_current_search(&self, main: MainThread, outline_view: NsOutlineView, event: NsEvent, search_string: Option<String>) -> bool);
    optional_requirement!("outlineView(_:userCanChangeVisibilityOf:)" fn outline_view_user_can_change_visibility_of(&self, main: MainThread, outline_view: NsOutlineView, column: NsTableColumn) -> bool);
    optional_requirement!("outlineView(_:userDidChangeVisibilityOf:)" fn outline_view_user_did_change_visibility_of(&self, main: MainThread, outline_view: NsOutlineView, columns: Vec<NsTableColumn>));
    optional_requirement!("selectionShouldChange(in:)" fn selection_should_change(&self, main: MainThread, outline_view: NsOutlineView) -> bool);
}
