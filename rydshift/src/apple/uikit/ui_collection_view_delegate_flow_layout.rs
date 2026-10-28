// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UICollectionViewDelegateFlowLayout`, which a type conforms to through an adapter: `AnyUiCollectionViewDelegateFlowLayout::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UICollectionViewDelegateFlowLayout")
)]
pub trait UiCollectionViewDelegateFlowLayout: Sized + 'static {
    optional_requirement!("collectionView(_:canEditItemAt:)" fn collection_view_can_edit_item_at(&self, main: MainThread, collection_view: UiCollectionView, index_path: IndexPath) -> bool);
    optional_requirement!("collectionView(_:canFocusItemAt:)" fn collection_view_can_focus_item_at(&self, main: MainThread, collection_view: UiCollectionView, index_path: IndexPath) -> bool);
    optional_requirement!("collectionView(_:canPerformPrimaryActionForItemAt:)" fn collection_view_can_perform_primary_action_for_item_at(&self, main: MainThread, collection_view: UiCollectionView, index_path: IndexPath) -> bool);
    optional_requirement!("collectionView(_:contextMenuConfiguration:dismissalPreviewForItemAt:)" fn collection_view_context_menu_configuration_dismissal_preview_for_item_at(&self, main: MainThread, collection_view: UiCollectionView, configuration: UiContextMenuConfiguration, index_path: IndexPath) -> Option<UiTargetedPreview>);
    optional_requirement!("collectionView(_:contextMenuConfigurationForItemsAt:point:)" fn collection_view_context_menu_configuration_for_items_at_point(&self, main: MainThread, collection_view: UiCollectionView, index_paths: Vec<IndexPath>, point: CgPoint) -> Option<UiContextMenuConfiguration>);
    optional_requirement!("collectionView(_:contextMenuConfiguration:highlightPreviewForItemAt:)" fn collection_view_context_menu_configuration_highlight_preview_for_item_at(&self, main: MainThread, collection_view: UiCollectionView, configuration: UiContextMenuConfiguration, index_path: IndexPath) -> Option<UiTargetedPreview>);
    optional_requirement!("collectionView(_:didBeginMultipleSelectionInteractionAt:)" fn collection_view_did_begin_multiple_selection_interaction_at(&self, main: MainThread, collection_view: UiCollectionView, index_path: IndexPath));
    optional_requirement!("collectionView(_:didDeselectItemAt:)" fn collection_view_did_deselect_item_at(&self, main: MainThread, collection_view: UiCollectionView, index_path: IndexPath));
    optional_requirement!("collectionView(_:didEndDisplaying:forItemAt:)" fn collection_view_did_end_displaying_for_item_at(&self, main: MainThread, collection_view: UiCollectionView, cell: UiCollectionViewCell, index_path: IndexPath));
    optional_requirement!("collectionView(_:didEndDisplayingSupplementaryView:forElementOfKind:at:)" fn collection_view_did_end_displaying_supplementary_view_for_element_of_kind_at(&self, main: MainThread, collection_view: UiCollectionView, view: UiCollectionReusableView, element_kind: String, index_path: IndexPath));
    optional_requirement!("collectionViewDidEndMultipleSelectionInteraction(_:)" fn collection_view_did_end_multiple_selection_interaction(&self, main: MainThread, collection_view: UiCollectionView));
    optional_requirement!("collectionView(_:didHighlightItemAt:)" fn collection_view_did_highlight_item_at(&self, main: MainThread, collection_view: UiCollectionView, index_path: IndexPath));
    optional_requirement!("collectionView(_:didSelectItemAt:)" fn collection_view_did_select_item_at(&self, main: MainThread, collection_view: UiCollectionView, index_path: IndexPath));
    optional_requirement!("collectionView(_:didUnhighlightItemAt:)" fn collection_view_did_unhighlight_item_at(&self, main: MainThread, collection_view: UiCollectionView, index_path: IndexPath));
    optional_requirement!("collectionView(_:didUpdateFocusIn:with:)" fn collection_view_did_update_focus_in_with(&self, main: MainThread, collection_view: UiCollectionView, context: UiCollectionViewFocusUpdateContext, coordinator: UiFocusAnimationCoordinator));
    optional_requirement!("collectionView(_:layout:insetForSectionAt:)" fn collection_view_layout_inset_for_section_at(&self, main: MainThread, collection_view: UiCollectionView, collection_view_layout: UiCollectionViewLayout, section: isize) -> UiEdgeInsets);
    optional_requirement!("collectionView(_:layout:referenceSizeForFooterInSection:)" fn collection_view_layout_reference_size_for_footer_in_section(&self, main: MainThread, collection_view: UiCollectionView, collection_view_layout: UiCollectionViewLayout, section: isize) -> CgSize);
    optional_requirement!("collectionView(_:layout:referenceSizeForHeaderInSection:)" fn collection_view_layout_reference_size_for_header_in_section(&self, main: MainThread, collection_view: UiCollectionView, collection_view_layout: UiCollectionViewLayout, section: isize) -> CgSize);
    optional_requirement!("collectionView(_:layout:sizeForItemAt:)" fn collection_view_layout_size_for_item_at(&self, main: MainThread, collection_view: UiCollectionView, collection_view_layout: UiCollectionViewLayout, index_path: IndexPath) -> CgSize);
    optional_requirement!("collectionView(_:performPrimaryActionForItemAt:)" fn collection_view_perform_primary_action_for_item_at(&self, main: MainThread, collection_view: UiCollectionView, index_path: IndexPath));
    optional_requirement!("collectionView(_:sceneActivationConfigurationForItemAt:point:)" fn collection_view_scene_activation_configuration_for_item_at_point(&self, main: MainThread, collection_view: UiCollectionView, index_path: IndexPath, point: CgPoint) -> Option<UiWindowSceneActivationConfiguration>);
    optional_requirement!("collectionView(_:selectionFollowsFocusForItemAt:)" fn collection_view_selection_follows_focus_for_item_at(&self, main: MainThread, collection_view: UiCollectionView, index_path: IndexPath) -> bool);
    optional_requirement!("collectionView(_:shouldBeginMultipleSelectionInteractionAt:)" fn collection_view_should_begin_multiple_selection_interaction_at(&self, main: MainThread, collection_view: UiCollectionView, index_path: IndexPath) -> bool);
    optional_requirement!("collectionView(_:shouldDeselectItemAt:)" fn collection_view_should_deselect_item_at(&self, main: MainThread, collection_view: UiCollectionView, index_path: IndexPath) -> bool);
    optional_requirement!("collectionView(_:shouldHighlightItemAt:)" fn collection_view_should_highlight_item_at(&self, main: MainThread, collection_view: UiCollectionView, index_path: IndexPath) -> bool);
    optional_requirement!("collectionView(_:shouldSelectItemAt:)" fn collection_view_should_select_item_at(&self, main: MainThread, collection_view: UiCollectionView, index_path: IndexPath) -> bool);
    optional_requirement!("collectionView(_:shouldSpringLoadItemAt:with:)" fn collection_view_should_spring_load_item_at_with(&self, main: MainThread, collection_view: UiCollectionView, index_path: IndexPath, context: AnyUiSpringLoadedInteractionContext) -> bool);
    optional_requirement!("collectionView(_:shouldUpdateFocusIn:)" fn collection_view_should_update_focus_in(&self, main: MainThread, collection_view: UiCollectionView, context: UiCollectionViewFocusUpdateContext) -> bool);
    optional_requirement!("collectionView(_:targetContentOffsetForProposedContentOffset:)" fn collection_view_target_content_offset_for_proposed_content_offset(&self, main: MainThread, collection_view: UiCollectionView, proposed_content_offset: CgPoint) -> CgPoint);
    optional_requirement!("collectionView(_:targetIndexPathForMoveOfItemFromOriginalIndexPath:atCurrentIndexPath:toProposedIndexPath:)" fn collection_view_target_index_path_for_move_of_item_from_original_index_path_at_current_index_path_to_proposed_index_path(&self, main: MainThread, collection_view: UiCollectionView, original_index_path: IndexPath, current_index_path: IndexPath, proposed_index_path: IndexPath) -> IndexPath);
    optional_requirement!("collectionView(_:transitionLayoutForOldLayout:newLayout:)" fn collection_view_transition_layout_for_old_layout_new_layout(&self, main: MainThread, collection_view: UiCollectionView, from_layout: UiCollectionViewLayout, to_layout: UiCollectionViewLayout) -> UiCollectionViewTransitionLayout);
    optional_requirement!("collectionView(_:willDisplayContextMenu:animator:)" fn collection_view_will_display_context_menu_animator(&self, main: MainThread, collection_view: UiCollectionView, configuration: UiContextMenuConfiguration, animator: Option<AnyUiContextMenuInteractionAnimating>));
    optional_requirement!("collectionView(_:willDisplay:forItemAt:)" fn collection_view_will_display_for_item_at(&self, main: MainThread, collection_view: UiCollectionView, cell: UiCollectionViewCell, index_path: IndexPath));
    optional_requirement!("collectionView(_:willDisplaySupplementaryView:forElementKind:at:)" fn collection_view_will_display_supplementary_view_for_element_kind_at(&self, main: MainThread, collection_view: UiCollectionView, view: UiCollectionReusableView, element_kind: String, index_path: IndexPath));
    optional_requirement!("collectionView(_:willEndContextMenuInteraction:animator:)" fn collection_view_will_end_context_menu_interaction_animator(&self, main: MainThread, collection_view: UiCollectionView, configuration: UiContextMenuConfiguration, animator: Option<AnyUiContextMenuInteractionAnimating>));
    optional_requirement!("collectionView(_:willPerformPreviewActionForMenuWith:animator:)" fn collection_view_will_perform_preview_action_for_menu_with_animator(&self, main: MainThread, collection_view: UiCollectionView, configuration: UiContextMenuConfiguration, animator: AnyUiContextMenuInteractionCommitAnimating));
    optional_requirement!("indexPathForPreferredFocusedView(in:)" fn index_path_for_preferred_focused_view(&self, main: MainThread, collection_view: UiCollectionView) -> Option<IndexPath>);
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
    optional_requirement!("viewForZooming(in:)" fn view_for_zooming(&self, main: MainThread, scroll_view: UiScrollView) -> Option<UiView>);
}
