// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITableViewDelegate`, which a type conforms to through an adapter: `AnyUiTableViewDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UITableViewDelegate"))]
pub trait UiTableViewDelegate: Sized + 'static {
    /// `UIKit.UITableViewDelegate.indexPathForPreferredFocusedView(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "indexPathForPreferredFocusedView(in:)")
    )]
    fn index_path_for_preferred_focused_view(
        &self,
        main: MainThread,
        table_view: UiTableView,
    ) -> Option<IndexPath> {
        let _ = table_view;
        main.never()
    }

    /// `UIKit.UITableViewDelegate.scrollViewDidChangeAdjustedContentInset(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidChangeAdjustedContentInset(_:)")
    )]
    fn scroll_view_did_change_adjusted_content_inset(
        &self,
        main: MainThread,
        scroll_view: UiScrollView,
    ) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UITableViewDelegate.scrollViewDidEndDecelerating(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidEndDecelerating(_:)")
    )]
    fn scroll_view_did_end_decelerating(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UITableViewDelegate.scrollViewDidEndDragging(_:willDecelerate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidEndDragging(_:willDecelerate:)")
    )]
    fn scroll_view_did_end_dragging(
        &self,
        main: MainThread,
        scroll_view: UiScrollView,
        decelerate: bool,
    ) {
        let _ = (scroll_view, decelerate);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.scrollViewDidEndScrollingAnimation(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidEndScrollingAnimation(_:)")
    )]
    fn scroll_view_did_end_scrolling_animation(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UITableViewDelegate.scrollViewDidScroll(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidScroll(_:)")
    )]
    fn scroll_view_did_scroll(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UITableViewDelegate.scrollViewDidScrollToTop(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidScrollToTop(_:)")
    )]
    fn scroll_view_did_scroll_to_top(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UITableViewDelegate.scrollViewDidZoom(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "scrollViewDidZoom(_:)"))]
    fn scroll_view_did_zoom(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UITableViewDelegate.scrollViewShouldScrollToTop(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewShouldScrollToTop(_:)")
    )]
    fn scroll_view_should_scroll_to_top(
        &self,
        main: MainThread,
        scroll_view: UiScrollView,
    ) -> bool {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UITableViewDelegate.scrollViewWillBeginDecelerating(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewWillBeginDecelerating(_:)")
    )]
    fn scroll_view_will_begin_decelerating(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UITableViewDelegate.scrollViewWillBeginDragging(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewWillBeginDragging(_:)")
    )]
    fn scroll_view_will_begin_dragging(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UITableViewDelegate.scrollViewWillBeginZooming(_:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewWillBeginZooming(_:with:)")
    )]
    fn scroll_view_will_begin_zooming(
        &self,
        main: MainThread,
        scroll_view: UiScrollView,
        view: Option<UiView>,
    ) {
        let _ = (scroll_view, view);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:accessoryButtonTappedForRowWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:accessoryButtonTappedForRowWith:)")
    )]
    fn table_view_accessory_button_tapped_for_row_with(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:canFocusRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:canFocusRowAt:)")
    )]
    fn table_view_can_focus_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:canPerformPrimaryActionForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:canPerformPrimaryActionForRowAt:)")
    )]
    fn table_view_can_perform_primary_action_for_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:contextMenuConfigurationForRowAt:point:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:contextMenuConfigurationForRowAt:point:)")
    )]
    fn table_view_context_menu_configuration_for_row_at_point(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
        point: CgPoint,
    ) -> Option<UiContextMenuConfiguration> {
        let _ = (table_view, index_path, point);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:didBeginMultipleSelectionInteractionAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:didBeginMultipleSelectionInteractionAt:)")
    )]
    fn table_view_did_begin_multiple_selection_interaction_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:didDeselectRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:didDeselectRowAt:)")
    )]
    fn table_view_did_deselect_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:didEndDisplayingFooterView:forSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:didEndDisplayingFooterView:forSection:)")
    )]
    fn table_view_did_end_displaying_footer_view_for_section(
        &self,
        main: MainThread,
        table_view: UiTableView,
        view: UiView,
        section: isize,
    ) {
        let _ = (table_view, view, section);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:didEndDisplaying:forRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:didEndDisplaying:forRowAt:)")
    )]
    fn table_view_did_end_displaying_for_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        cell: UiTableViewCell,
        index_path: IndexPath,
    ) {
        let _ = (table_view, cell, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:didEndDisplayingHeaderView:forSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:didEndDisplayingHeaderView:forSection:)")
    )]
    fn table_view_did_end_displaying_header_view_for_section(
        &self,
        main: MainThread,
        table_view: UiTableView,
        view: UiView,
        section: isize,
    ) {
        let _ = (table_view, view, section);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:didEndEditingRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:didEndEditingRowAt:)")
    )]
    fn table_view_did_end_editing_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: Option<IndexPath>,
    ) {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableViewDidEndMultipleSelectionInteraction(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableViewDidEndMultipleSelectionInteraction(_:)")
    )]
    fn table_view_did_end_multiple_selection_interaction(
        &self,
        main: MainThread,
        table_view: UiTableView,
    ) {
        let _ = table_view;
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:didHighlightRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:didHighlightRowAt:)")
    )]
    fn table_view_did_highlight_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:didSelectRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:didSelectRowAt:)")
    )]
    fn table_view_did_select_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:didUnhighlightRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:didUnhighlightRowAt:)")
    )]
    fn table_view_did_unhighlight_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:didUpdateFocusIn:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:didUpdateFocusIn:with:)")
    )]
    fn table_view_did_update_focus_in_with(
        &self,
        main: MainThread,
        table_view: UiTableView,
        context: UiTableViewFocusUpdateContext,
        coordinator: UiFocusAnimationCoordinator,
    ) {
        let _ = (table_view, context, coordinator);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:editingStyleForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:editingStyleForRowAt:)")
    )]
    fn table_view_editing_style_for_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) -> UiTableViewCellEditingStyle {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:indentationLevelForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:indentationLevelForRowAt:)")
    )]
    fn table_view_indentation_level_for_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) -> isize {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:leadingSwipeActionsConfigurationForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "tableView(_:leadingSwipeActionsConfigurationForRowAt:)"
        )
    )]
    fn table_view_leading_swipe_actions_configuration_for_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) -> Option<UiSwipeActionsConfiguration> {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:performPrimaryActionForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:performPrimaryActionForRowAt:)")
    )]
    fn table_view_perform_primary_action_for_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:previewForDismissingContextMenuWithConfiguration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "tableView(_:previewForDismissingContextMenuWithConfiguration:)"
        )
    )]
    fn table_view_preview_for_dismissing_context_menu_with_configuration(
        &self,
        main: MainThread,
        table_view: UiTableView,
        configuration: UiContextMenuConfiguration,
    ) -> Option<UiTargetedPreview> {
        let _ = (table_view, configuration);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:previewForHighlightingContextMenuWithConfiguration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "tableView(_:previewForHighlightingContextMenuWithConfiguration:)"
        )
    )]
    fn table_view_preview_for_highlighting_context_menu_with_configuration(
        &self,
        main: MainThread,
        table_view: UiTableView,
        configuration: UiContextMenuConfiguration,
    ) -> Option<UiTargetedPreview> {
        let _ = (table_view, configuration);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:selectionFollowsFocusForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:selectionFollowsFocusForRowAt:)")
    )]
    fn table_view_selection_follows_focus_for_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:shouldBeginMultipleSelectionInteractionAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "tableView(_:shouldBeginMultipleSelectionInteractionAt:)"
        )
    )]
    fn table_view_should_begin_multiple_selection_interaction_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:shouldHighlightRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:shouldHighlightRowAt:)")
    )]
    fn table_view_should_highlight_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:shouldIndentWhileEditingRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:shouldIndentWhileEditingRowAt:)")
    )]
    fn table_view_should_indent_while_editing_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:shouldSpringLoadRowAt:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:shouldSpringLoadRowAt:with:)")
    )]
    fn table_view_should_spring_load_row_at_with(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
        context: AnyUiSpringLoadedInteractionContext,
    ) -> bool {
        let _ = (table_view, index_path, context);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:shouldUpdateFocusIn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:shouldUpdateFocusIn:)")
    )]
    fn table_view_should_update_focus_in(
        &self,
        main: MainThread,
        table_view: UiTableView,
        context: UiTableViewFocusUpdateContext,
    ) -> bool {
        let _ = (table_view, context);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:targetIndexPathForMoveFromRowAt:toProposedIndexPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "tableView(_:targetIndexPathForMoveFromRowAt:toProposedIndexPath:)"
        )
    )]
    fn table_view_target_index_path_for_move_from_row_at_to_proposed_index_path(
        &self,
        main: MainThread,
        table_view: UiTableView,
        source_index_path: IndexPath,
        proposed_destination_index_path: IndexPath,
    ) -> IndexPath {
        let _ = (
            table_view,
            source_index_path,
            proposed_destination_index_path,
        );
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:titleForDeleteConfirmationButtonForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "tableView(_:titleForDeleteConfirmationButtonForRowAt:)"
        )
    )]
    fn table_view_title_for_delete_confirmation_button_for_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) -> Option<String> {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:trailingSwipeActionsConfigurationForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "tableView(_:trailingSwipeActionsConfigurationForRowAt:)"
        )
    )]
    fn table_view_trailing_swipe_actions_configuration_for_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) -> Option<UiSwipeActionsConfiguration> {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:viewForFooterInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:viewForFooterInSection:)")
    )]
    fn table_view_view_for_footer_in_section(
        &self,
        main: MainThread,
        table_view: UiTableView,
        section: isize,
    ) -> Option<UiView> {
        let _ = (table_view, section);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:viewForHeaderInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:viewForHeaderInSection:)")
    )]
    fn table_view_view_for_header_in_section(
        &self,
        main: MainThread,
        table_view: UiTableView,
        section: isize,
    ) -> Option<UiView> {
        let _ = (table_view, section);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:willBeginEditingRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:willBeginEditingRowAt:)")
    )]
    fn table_view_will_begin_editing_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:willDeselectRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:willDeselectRowAt:)")
    )]
    fn table_view_will_deselect_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) -> Option<IndexPath> {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:willDisplayContextMenu:animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:willDisplayContextMenu:animator:)")
    )]
    fn table_view_will_display_context_menu_animator(
        &self,
        main: MainThread,
        table_view: UiTableView,
        configuration: UiContextMenuConfiguration,
        animator: Option<AnyUiContextMenuInteractionAnimating>,
    ) {
        let _ = (table_view, configuration, animator);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:willDisplayFooterView:forSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:willDisplayFooterView:forSection:)")
    )]
    fn table_view_will_display_footer_view_for_section(
        &self,
        main: MainThread,
        table_view: UiTableView,
        view: UiView,
        section: isize,
    ) {
        let _ = (table_view, view, section);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:willDisplay:forRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:willDisplay:forRowAt:)")
    )]
    fn table_view_will_display_for_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        cell: UiTableViewCell,
        index_path: IndexPath,
    ) {
        let _ = (table_view, cell, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:willDisplayHeaderView:forSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:willDisplayHeaderView:forSection:)")
    )]
    fn table_view_will_display_header_view_for_section(
        &self,
        main: MainThread,
        table_view: UiTableView,
        view: UiView,
        section: isize,
    ) {
        let _ = (table_view, view, section);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:willEndContextMenuInteraction:animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:willEndContextMenuInteraction:animator:)")
    )]
    fn table_view_will_end_context_menu_interaction_animator(
        &self,
        main: MainThread,
        table_view: UiTableView,
        configuration: UiContextMenuConfiguration,
        animator: Option<AnyUiContextMenuInteractionAnimating>,
    ) {
        let _ = (table_view, configuration, animator);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:willPerformPreviewActionForMenuWith:animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "tableView(_:willPerformPreviewActionForMenuWith:animator:)"
        )
    )]
    fn table_view_will_perform_preview_action_for_menu_with_animator(
        &self,
        main: MainThread,
        table_view: UiTableView,
        configuration: UiContextMenuConfiguration,
        animator: AnyUiContextMenuInteractionCommitAnimating,
    ) {
        let _ = (table_view, configuration, animator);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.tableView(_:willSelectRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:willSelectRowAt:)")
    )]
    fn table_view_will_select_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) -> Option<IndexPath> {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDelegate.viewForZooming(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "viewForZooming(in:)"))]
    fn view_for_zooming(&self, main: MainThread, scroll_view: UiScrollView) -> Option<UiView> {
        let _ = scroll_view;
        main.never()
    }
}
