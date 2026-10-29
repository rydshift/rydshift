// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSOutlineViewDelegate`, which a type conforms to through an adapter: `AnyNsOutlineViewDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSOutlineViewDelegate")
)]
pub trait NsOutlineViewDelegate: Sized + 'static {
    /// `AppKit.NSOutlineViewDelegate.control(_:didFailToFormatString:errorDescription:)`.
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

    /// `AppKit.NSOutlineViewDelegate.control(_:didFailToValidatePartialString:errorDescription:)`.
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

    /// `AppKit.NSOutlineViewDelegate.controlTextDidBeginEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidBeginEditing(_:)")
    )]
    fn control_text_did_begin_editing(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.controlTextDidChange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidChange(_:)")
    )]
    fn control_text_did_change(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.controlTextDidEndEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidEndEditing(_:)")
    )]
    fn control_text_did_end_editing(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.control(_:textShouldBeginEditing:)`.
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

    /// `AppKit.NSOutlineViewDelegate.control(_:textShouldEndEditing:)`.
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

    /// `AppKit.NSOutlineViewDelegate.outlineViewColumnDidMove(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "outlineViewColumnDidMove(_:)")
    )]
    fn outline_view_column_did_move(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.outlineViewColumnDidResize(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "outlineViewColumnDidResize(_:)")
    )]
    fn outline_view_column_did_resize(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.outlineView(_:didAdd:forRow:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "outlineView(_:didAdd:forRow:)")
    )]
    fn outline_view_did_add_for_row(
        &self,
        main: MainThread,
        outline_view: NsOutlineView,
        row_view: NsTableRowView,
        row: isize,
    ) {
        let _ = (outline_view, row_view, row);
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.outlineView(_:didClick:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "outlineView(_:didClick:)")
    )]
    fn outline_view_did_click(
        &self,
        main: MainThread,
        outline_view: NsOutlineView,
        table_column: NsTableColumn,
    ) {
        let _ = (outline_view, table_column);
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.outlineView(_:didDrag:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "outlineView(_:didDrag:)")
    )]
    fn outline_view_did_drag(
        &self,
        main: MainThread,
        outline_view: NsOutlineView,
        table_column: NsTableColumn,
    ) {
        let _ = (outline_view, table_column);
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.outlineView(_:didRemove:forRow:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "outlineView(_:didRemove:forRow:)")
    )]
    fn outline_view_did_remove_for_row(
        &self,
        main: MainThread,
        outline_view: NsOutlineView,
        row_view: NsTableRowView,
        row: isize,
    ) {
        let _ = (outline_view, row_view, row);
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.outlineViewItemDidCollapse(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "outlineViewItemDidCollapse(_:)")
    )]
    fn outline_view_item_did_collapse(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.outlineViewItemDidExpand(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "outlineViewItemDidExpand(_:)")
    )]
    fn outline_view_item_did_expand(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.outlineViewItemWillCollapse(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "outlineViewItemWillCollapse(_:)")
    )]
    fn outline_view_item_will_collapse(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.outlineViewItemWillExpand(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "outlineViewItemWillExpand(_:)")
    )]
    fn outline_view_item_will_expand(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.outlineView(_:mouseDownInHeaderOf:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "outlineView(_:mouseDownInHeaderOf:)")
    )]
    fn outline_view_mouse_down_in_header_of(
        &self,
        main: MainThread,
        outline_view: NsOutlineView,
        table_column: NsTableColumn,
    ) {
        let _ = (outline_view, table_column);
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.outlineViewSelectionDidChange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "outlineViewSelectionDidChange(_:)")
    )]
    fn outline_view_selection_did_change(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.outlineView(_:selectionIndexesForProposedSelection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "outlineView(_:selectionIndexesForProposedSelection:)")
    )]
    fn outline_view_selection_indexes_for_proposed_selection(
        &self,
        main: MainThread,
        outline_view: NsOutlineView,
        proposed_selection_indexes: IndexSet,
    ) -> IndexSet {
        let _ = (outline_view, proposed_selection_indexes);
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.outlineViewSelectionIsChanging(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "outlineViewSelectionIsChanging(_:)")
    )]
    fn outline_view_selection_is_changing(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.outlineView(_:shouldReorderColumn:toColumn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "outlineView(_:shouldReorderColumn:toColumn:)")
    )]
    fn outline_view_should_reorder_column_to_column(
        &self,
        main: MainThread,
        outline_view: NsOutlineView,
        column_index: isize,
        new_column_index: isize,
    ) -> bool {
        let _ = (outline_view, column_index, new_column_index);
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.outlineView(_:shouldSelect:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "outlineView(_:shouldSelect:)")
    )]
    fn outline_view_should_select(
        &self,
        main: MainThread,
        outline_view: NsOutlineView,
        table_column: Option<NsTableColumn>,
    ) -> bool {
        let _ = (outline_view, table_column);
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.outlineView(_:shouldTypeSelectFor:withCurrentSearch:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "outlineView(_:shouldTypeSelectFor:withCurrentSearch:)"
        )
    )]
    fn outline_view_should_type_select_for_with_current_search(
        &self,
        main: MainThread,
        outline_view: NsOutlineView,
        event: NsEvent,
        search_string: Option<String>,
    ) -> bool {
        let _ = (outline_view, event, search_string);
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.outlineView(_:userCanChangeVisibilityOf:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "outlineView(_:userCanChangeVisibilityOf:)")
    )]
    fn outline_view_user_can_change_visibility_of(
        &self,
        main: MainThread,
        outline_view: NsOutlineView,
        column: NsTableColumn,
    ) -> bool {
        let _ = (outline_view, column);
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.outlineView(_:userDidChangeVisibilityOf:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "outlineView(_:userDidChangeVisibilityOf:)")
    )]
    fn outline_view_user_did_change_visibility_of(
        &self,
        main: MainThread,
        outline_view: NsOutlineView,
        columns: Vec<NsTableColumn>,
    ) {
        let _ = (outline_view, columns);
        main.never()
    }

    /// `AppKit.NSOutlineViewDelegate.selectionShouldChange(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "selectionShouldChange(in:)")
    )]
    fn selection_should_change(&self, main: MainThread, outline_view: NsOutlineView) -> bool {
        let _ = outline_view;
        main.never()
    }
}
