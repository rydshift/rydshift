// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITableViewDelegate`, which a type conforms to through an adapter: `AnyUiTableViewDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UITableViewDelegate"))]
pub trait UiTableViewDelegate: Sized + 'static {
    optional_requirement!("indexPathForPreferredFocusedView(in:)" fn index_path_for_preferred_focused_view(&self, main: MainThread, table_view: UiTableView) -> Option<IndexPath>);
    optional_requirement!("scrollViewDidChangeAdjustedContentInset(_:)" fn scroll_view_did_change_adjusted_content_inset(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewDidEndDecelerating(_:)" fn scroll_view_did_end_decelerating(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewDidEndDragging(_:willDecelerate:)" fn scroll_view_did_end_dragging(&self, main: MainThread, scroll_view: UiScrollView, decelerate: bool));
    optional_requirement!("scrollViewDidEndScrollingAnimation(_:)" fn scroll_view_did_end_scrolling_animation(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewDidScroll(_:)" fn scroll_view_did_scroll(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewDidScrollToTop(_:)" fn scroll_view_did_scroll_to_top(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewDidZoom(_:)" fn scroll_view_did_zoom(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewShouldScrollToTop(_:)" fn scroll_view_should_scroll_to_top(&self, main: MainThread, scroll_view: UiScrollView) -> bool);
    optional_requirement!("scrollViewWillBeginDecelerating(_:)" fn scroll_view_will_begin_decelerating(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewWillBeginDragging(_:)" fn scroll_view_will_begin_dragging(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewWillBeginZooming(_:with:)" fn scroll_view_will_begin_zooming(&self, main: MainThread, scroll_view: UiScrollView, view: Option<UiView>));
    optional_requirement!("tableView(_:accessoryButtonTappedForRowWith:)" fn table_view_accessory_button_tapped_for_row_with(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath));
    optional_requirement!("tableView(_:canFocusRowAt:)" fn table_view_can_focus_row_at(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath) -> bool);
    optional_requirement!("tableView(_:canPerformPrimaryActionForRowAt:)" fn table_view_can_perform_primary_action_for_row_at(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath) -> bool);
    optional_requirement!("tableView(_:contextMenuConfigurationForRowAt:point:)" fn table_view_context_menu_configuration_for_row_at_point(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath, point: CgPoint) -> Option<UiContextMenuConfiguration>);
    optional_requirement!("tableView(_:didBeginMultipleSelectionInteractionAt:)" fn table_view_did_begin_multiple_selection_interaction_at(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath));
    optional_requirement!("tableView(_:didDeselectRowAt:)" fn table_view_did_deselect_row_at(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath));
    optional_requirement!("tableView(_:didEndDisplayingFooterView:forSection:)" fn table_view_did_end_displaying_footer_view_for_section(&self, main: MainThread, table_view: UiTableView, view: UiView, section: isize));
    optional_requirement!("tableView(_:didEndDisplaying:forRowAt:)" fn table_view_did_end_displaying_for_row_at(&self, main: MainThread, table_view: UiTableView, cell: UiTableViewCell, index_path: IndexPath));
    optional_requirement!("tableView(_:didEndDisplayingHeaderView:forSection:)" fn table_view_did_end_displaying_header_view_for_section(&self, main: MainThread, table_view: UiTableView, view: UiView, section: isize));
    optional_requirement!("tableView(_:didEndEditingRowAt:)" fn table_view_did_end_editing_row_at(&self, main: MainThread, table_view: UiTableView, index_path: Option<IndexPath>));
    optional_requirement!("tableViewDidEndMultipleSelectionInteraction(_:)" fn table_view_did_end_multiple_selection_interaction(&self, main: MainThread, table_view: UiTableView));
    optional_requirement!("tableView(_:didHighlightRowAt:)" fn table_view_did_highlight_row_at(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath));
    optional_requirement!("tableView(_:didSelectRowAt:)" fn table_view_did_select_row_at(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath));
    optional_requirement!("tableView(_:didUnhighlightRowAt:)" fn table_view_did_unhighlight_row_at(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath));
    optional_requirement!("tableView(_:didUpdateFocusIn:with:)" fn table_view_did_update_focus_in_with(&self, main: MainThread, table_view: UiTableView, context: UiTableViewFocusUpdateContext, coordinator: UiFocusAnimationCoordinator));
    optional_requirement!("tableView(_:editingStyleForRowAt:)" fn table_view_editing_style_for_row_at(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath) -> UiTableViewCellEditingStyle);
    optional_requirement!("tableView(_:indentationLevelForRowAt:)" fn table_view_indentation_level_for_row_at(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath) -> isize);
    optional_requirement!("tableView(_:leadingSwipeActionsConfigurationForRowAt:)" fn table_view_leading_swipe_actions_configuration_for_row_at(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath) -> Option<UiSwipeActionsConfiguration>);
    optional_requirement!("tableView(_:performPrimaryActionForRowAt:)" fn table_view_perform_primary_action_for_row_at(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath));
    optional_requirement!("tableView(_:previewForDismissingContextMenuWithConfiguration:)" fn table_view_preview_for_dismissing_context_menu_with_configuration(&self, main: MainThread, table_view: UiTableView, configuration: UiContextMenuConfiguration) -> Option<UiTargetedPreview>);
    optional_requirement!("tableView(_:previewForHighlightingContextMenuWithConfiguration:)" fn table_view_preview_for_highlighting_context_menu_with_configuration(&self, main: MainThread, table_view: UiTableView, configuration: UiContextMenuConfiguration) -> Option<UiTargetedPreview>);
    optional_requirement!("tableView(_:selectionFollowsFocusForRowAt:)" fn table_view_selection_follows_focus_for_row_at(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath) -> bool);
    optional_requirement!("tableView(_:shouldBeginMultipleSelectionInteractionAt:)" fn table_view_should_begin_multiple_selection_interaction_at(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath) -> bool);
    optional_requirement!("tableView(_:shouldHighlightRowAt:)" fn table_view_should_highlight_row_at(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath) -> bool);
    optional_requirement!("tableView(_:shouldIndentWhileEditingRowAt:)" fn table_view_should_indent_while_editing_row_at(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath) -> bool);
    optional_requirement!("tableView(_:shouldSpringLoadRowAt:with:)" fn table_view_should_spring_load_row_at_with(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath, context: AnyUiSpringLoadedInteractionContext) -> bool);
    optional_requirement!("tableView(_:shouldUpdateFocusIn:)" fn table_view_should_update_focus_in(&self, main: MainThread, table_view: UiTableView, context: UiTableViewFocusUpdateContext) -> bool);
    optional_requirement!("tableView(_:targetIndexPathForMoveFromRowAt:toProposedIndexPath:)" fn table_view_target_index_path_for_move_from_row_at_to_proposed_index_path(&self, main: MainThread, table_view: UiTableView, source_index_path: IndexPath, proposed_destination_index_path: IndexPath) -> IndexPath);
    optional_requirement!("tableView(_:titleForDeleteConfirmationButtonForRowAt:)" fn table_view_title_for_delete_confirmation_button_for_row_at(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath) -> Option<String>);
    optional_requirement!("tableView(_:trailingSwipeActionsConfigurationForRowAt:)" fn table_view_trailing_swipe_actions_configuration_for_row_at(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath) -> Option<UiSwipeActionsConfiguration>);
    optional_requirement!("tableView(_:viewForFooterInSection:)" fn table_view_view_for_footer_in_section(&self, main: MainThread, table_view: UiTableView, section: isize) -> Option<UiView>);
    optional_requirement!("tableView(_:viewForHeaderInSection:)" fn table_view_view_for_header_in_section(&self, main: MainThread, table_view: UiTableView, section: isize) -> Option<UiView>);
    optional_requirement!("tableView(_:willBeginEditingRowAt:)" fn table_view_will_begin_editing_row_at(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath));
    optional_requirement!("tableView(_:willDeselectRowAt:)" fn table_view_will_deselect_row_at(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath) -> Option<IndexPath>);
    optional_requirement!("tableView(_:willDisplayContextMenu:animator:)" fn table_view_will_display_context_menu_animator(&self, main: MainThread, table_view: UiTableView, configuration: UiContextMenuConfiguration, animator: Option<AnyUiContextMenuInteractionAnimating>));
    optional_requirement!("tableView(_:willDisplayFooterView:forSection:)" fn table_view_will_display_footer_view_for_section(&self, main: MainThread, table_view: UiTableView, view: UiView, section: isize));
    optional_requirement!("tableView(_:willDisplay:forRowAt:)" fn table_view_will_display_for_row_at(&self, main: MainThread, table_view: UiTableView, cell: UiTableViewCell, index_path: IndexPath));
    optional_requirement!("tableView(_:willDisplayHeaderView:forSection:)" fn table_view_will_display_header_view_for_section(&self, main: MainThread, table_view: UiTableView, view: UiView, section: isize));
    optional_requirement!("tableView(_:willEndContextMenuInteraction:animator:)" fn table_view_will_end_context_menu_interaction_animator(&self, main: MainThread, table_view: UiTableView, configuration: UiContextMenuConfiguration, animator: Option<AnyUiContextMenuInteractionAnimating>));
    optional_requirement!("tableView(_:willPerformPreviewActionForMenuWith:animator:)" fn table_view_will_perform_preview_action_for_menu_with_animator(&self, main: MainThread, table_view: UiTableView, configuration: UiContextMenuConfiguration, animator: AnyUiContextMenuInteractionCommitAnimating));
    optional_requirement!("tableView(_:willSelectRowAt:)" fn table_view_will_select_row_at(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath) -> Option<IndexPath>);
    optional_requirement!("viewForZooming(in:)" fn view_for_zooming(&self, main: MainThread, scroll_view: UiScrollView) -> Option<UiView>);
}
