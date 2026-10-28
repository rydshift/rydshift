// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableViewController {
    /// `UIKit.UITableViewController.tableView(_:leadingSwipeActionsConfigurationForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:leadingSwipeActionsConfigurationForRowAt:)")
    )]
    pub fn table_view_leading_swipe_actions_configuration_for_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> Option<UiSwipeActionsConfiguration> {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:trailingSwipeActionsConfigurationForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:trailingSwipeActionsConfigurationForRowAt:)")
    )]
    pub fn table_view_trailing_swipe_actions_configuration_for_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> Option<UiSwipeActionsConfiguration> {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:shouldIndentWhileEditingRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:shouldIndentWhileEditingRowAt:)")
    )]
    pub fn table_view_should_indent_while_editing_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:willBeginEditingRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:willBeginEditingRowAt:)")
    )]
    pub fn table_view_will_begin_editing_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:didEndEditingRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:didEndEditingRowAt:)")
    )]
    pub fn table_view_did_end_editing_row_at(
        &self,
        table_view: &UiTableView,
        index_path: Option<&IndexPath>,
    ) {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:targetIndexPathForMoveFromRowAt:toProposedIndexPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "tableView(_:targetIndexPathForMoveFromRowAt:toProposedIndexPath:)"
        )
    )]
    pub fn table_view_target_index_path_for_move_from_row_at_to_proposed_index_path(
        &self,
        table_view: &UiTableView,
        source_index_path: &IndexPath,
        proposed_destination_index_path: &IndexPath,
    ) -> IndexPath {
        let _ = (
            table_view,
            source_index_path,
            proposed_destination_index_path,
        );
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:indentationLevelForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:indentationLevelForRowAt:)")
    )]
    pub fn table_view_indentation_level_for_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> isize {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:canFocusRowAt:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tableView(_:canFocusRowAt:)"))]
    pub fn table_view_can_focus_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:shouldUpdateFocusIn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:shouldUpdateFocusIn:)")
    )]
    pub fn table_view_should_update_focus_in(
        &self,
        table_view: &UiTableView,
        context: &UiTableViewFocusUpdateContext,
    ) -> bool {
        let _ = (table_view, context);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:didUpdateFocusIn:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:didUpdateFocusIn:with:)")
    )]
    pub fn table_view_did_update_focus_in_with(
        &self,
        table_view: &UiTableView,
        context: &UiTableViewFocusUpdateContext,
        coordinator: &UiFocusAnimationCoordinator,
    ) {
        let _ = (table_view, context, coordinator);
        match self.absent {}
    }
}

impl UiTableViewController {
    /// `UIKit.UITableViewController.indexPathForPreferredFocusedView(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexPathForPreferredFocusedView(in:)")
    )]
    pub fn index_path_for_preferred_focused_view(
        &self,
        table_view: &UiTableView,
    ) -> Option<IndexPath> {
        let _ = table_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:selectionFollowsFocusForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:selectionFollowsFocusForRowAt:)")
    )]
    pub fn table_view_selection_follows_focus_for_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:shouldBeginMultipleSelectionInteractionAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:shouldBeginMultipleSelectionInteractionAt:)")
    )]
    pub fn table_view_should_begin_multiple_selection_interaction_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:didBeginMultipleSelectionInteractionAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:didBeginMultipleSelectionInteractionAt:)")
    )]
    pub fn table_view_did_begin_multiple_selection_interaction_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableViewDidEndMultipleSelectionInteraction(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableViewDidEndMultipleSelectionInteraction(_:)")
    )]
    pub fn table_view_did_end_multiple_selection_interaction(&self, table_view: &UiTableView) {
        let _ = table_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:contextMenuConfigurationForRowAt:point:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:contextMenuConfigurationForRowAt:point:)")
    )]
    pub fn table_view_context_menu_configuration_for_row_at_point(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
        point: CgPoint,
    ) -> Option<UiContextMenuConfiguration> {
        let _ = (table_view, index_path, point);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:previewForHighlightingContextMenuWithConfiguration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "tableView(_:previewForHighlightingContextMenuWithConfiguration:)"
        )
    )]
    pub fn table_view_preview_for_highlighting_context_menu_with_configuration(
        &self,
        table_view: &UiTableView,
        configuration: &UiContextMenuConfiguration,
    ) -> Option<UiTargetedPreview> {
        let _ = (table_view, configuration);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:previewForDismissingContextMenuWithConfiguration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "tableView(_:previewForDismissingContextMenuWithConfiguration:)"
        )
    )]
    pub fn table_view_preview_for_dismissing_context_menu_with_configuration(
        &self,
        table_view: &UiTableView,
        configuration: &UiContextMenuConfiguration,
    ) -> Option<UiTargetedPreview> {
        let _ = (table_view, configuration);
        match self.absent {}
    }
}
