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
    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:canEditItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:canEditItemAt:)")
    )]
    fn collection_view_can_edit_item_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_path: IndexPath,
    ) -> bool {
        let _ = (collection_view, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:canFocusItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:canFocusItemAt:)")
    )]
    fn collection_view_can_focus_item_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_path: IndexPath,
    ) -> bool {
        let _ = (collection_view, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:canPerformPrimaryActionForItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:canPerformPrimaryActionForItemAt:)")
    )]
    fn collection_view_can_perform_primary_action_for_item_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_path: IndexPath,
    ) -> bool {
        let _ = (collection_view, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:contextMenuConfiguration:dismissalPreviewForItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:contextMenuConfiguration:dismissalPreviewForItemAt:)"
        )
    )]
    fn collection_view_context_menu_configuration_dismissal_preview_for_item_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        configuration: UiContextMenuConfiguration,
        index_path: IndexPath,
    ) -> Option<UiTargetedPreview> {
        let _ = (collection_view, configuration, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:contextMenuConfigurationForItemsAt:point:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:contextMenuConfigurationForItemsAt:point:)"
        )
    )]
    fn collection_view_context_menu_configuration_for_items_at_point(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_paths: Vec<IndexPath>,
        point: CgPoint,
    ) -> Option<UiContextMenuConfiguration> {
        let _ = (collection_view, index_paths, point);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:contextMenuConfiguration:highlightPreviewForItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:contextMenuConfiguration:highlightPreviewForItemAt:)"
        )
    )]
    fn collection_view_context_menu_configuration_highlight_preview_for_item_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        configuration: UiContextMenuConfiguration,
        index_path: IndexPath,
    ) -> Option<UiTargetedPreview> {
        let _ = (collection_view, configuration, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:didBeginMultipleSelectionInteractionAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:didBeginMultipleSelectionInteractionAt:)"
        )
    )]
    fn collection_view_did_begin_multiple_selection_interaction_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_path: IndexPath,
    ) {
        let _ = (collection_view, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:didDeselectItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:didDeselectItemAt:)")
    )]
    fn collection_view_did_deselect_item_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_path: IndexPath,
    ) {
        let _ = (collection_view, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:didEndDisplaying:forItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:didEndDisplaying:forItemAt:)")
    )]
    fn collection_view_did_end_displaying_for_item_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        cell: UiCollectionViewCell,
        index_path: IndexPath,
    ) {
        let _ = (collection_view, cell, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:didEndDisplayingSupplementaryView:forElementOfKind:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:didEndDisplayingSupplementaryView:forElementOfKind:at:)"
        )
    )]
    fn collection_view_did_end_displaying_supplementary_view_for_element_of_kind_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        view: UiCollectionReusableView,
        element_kind: String,
        index_path: IndexPath,
    ) {
        let _ = (collection_view, view, element_kind, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionViewDidEndMultipleSelectionInteraction(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionViewDidEndMultipleSelectionInteraction(_:)")
    )]
    fn collection_view_did_end_multiple_selection_interaction(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
    ) {
        let _ = collection_view;
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:didHighlightItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:didHighlightItemAt:)")
    )]
    fn collection_view_did_highlight_item_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_path: IndexPath,
    ) {
        let _ = (collection_view, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:didSelectItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:didSelectItemAt:)")
    )]
    fn collection_view_did_select_item_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_path: IndexPath,
    ) {
        let _ = (collection_view, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:didUnhighlightItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:didUnhighlightItemAt:)")
    )]
    fn collection_view_did_unhighlight_item_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_path: IndexPath,
    ) {
        let _ = (collection_view, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:didUpdateFocusIn:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:didUpdateFocusIn:with:)")
    )]
    fn collection_view_did_update_focus_in_with(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        context: UiCollectionViewFocusUpdateContext,
        coordinator: UiFocusAnimationCoordinator,
    ) {
        let _ = (collection_view, context, coordinator);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:layout:insetForSectionAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:layout:insetForSectionAt:)")
    )]
    fn collection_view_layout_inset_for_section_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        collection_view_layout: UiCollectionViewLayout,
        section: isize,
    ) -> UiEdgeInsets {
        let _ = (collection_view, collection_view_layout, section);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:layout:referenceSizeForFooterInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:layout:referenceSizeForFooterInSection:)"
        )
    )]
    fn collection_view_layout_reference_size_for_footer_in_section(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        collection_view_layout: UiCollectionViewLayout,
        section: isize,
    ) -> CgSize {
        let _ = (collection_view, collection_view_layout, section);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:layout:referenceSizeForHeaderInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:layout:referenceSizeForHeaderInSection:)"
        )
    )]
    fn collection_view_layout_reference_size_for_header_in_section(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        collection_view_layout: UiCollectionViewLayout,
        section: isize,
    ) -> CgSize {
        let _ = (collection_view, collection_view_layout, section);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:layout:sizeForItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:layout:sizeForItemAt:)")
    )]
    fn collection_view_layout_size_for_item_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        collection_view_layout: UiCollectionViewLayout,
        index_path: IndexPath,
    ) -> CgSize {
        let _ = (collection_view, collection_view_layout, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:performPrimaryActionForItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:performPrimaryActionForItemAt:)")
    )]
    fn collection_view_perform_primary_action_for_item_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_path: IndexPath,
    ) {
        let _ = (collection_view, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:sceneActivationConfigurationForItemAt:point:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:sceneActivationConfigurationForItemAt:point:)"
        )
    )]
    fn collection_view_scene_activation_configuration_for_item_at_point(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_path: IndexPath,
        point: CgPoint,
    ) -> Option<UiWindowSceneActivationConfiguration> {
        let _ = (collection_view, index_path, point);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:selectionFollowsFocusForItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:selectionFollowsFocusForItemAt:)")
    )]
    fn collection_view_selection_follows_focus_for_item_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_path: IndexPath,
    ) -> bool {
        let _ = (collection_view, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:shouldBeginMultipleSelectionInteractionAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:shouldBeginMultipleSelectionInteractionAt:)"
        )
    )]
    fn collection_view_should_begin_multiple_selection_interaction_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_path: IndexPath,
    ) -> bool {
        let _ = (collection_view, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:shouldDeselectItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:shouldDeselectItemAt:)")
    )]
    fn collection_view_should_deselect_item_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_path: IndexPath,
    ) -> bool {
        let _ = (collection_view, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:shouldHighlightItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:shouldHighlightItemAt:)")
    )]
    fn collection_view_should_highlight_item_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_path: IndexPath,
    ) -> bool {
        let _ = (collection_view, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:shouldSelectItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:shouldSelectItemAt:)")
    )]
    fn collection_view_should_select_item_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_path: IndexPath,
    ) -> bool {
        let _ = (collection_view, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:shouldSpringLoadItemAt:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:shouldSpringLoadItemAt:with:)")
    )]
    fn collection_view_should_spring_load_item_at_with(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_path: IndexPath,
        context: AnyUiSpringLoadedInteractionContext,
    ) -> bool {
        let _ = (collection_view, index_path, context);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:shouldUpdateFocusIn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:shouldUpdateFocusIn:)")
    )]
    fn collection_view_should_update_focus_in(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        context: UiCollectionViewFocusUpdateContext,
    ) -> bool {
        let _ = (collection_view, context);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:targetContentOffsetForProposedContentOffset:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:targetContentOffsetForProposedContentOffset:)"
        )
    )]
    fn collection_view_target_content_offset_for_proposed_content_offset(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        proposed_content_offset: CgPoint,
    ) -> CgPoint {
        let _ = (collection_view, proposed_content_offset);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:targetIndexPathForMoveOfItemFromOriginalIndexPath:atCurrentIndexPath:toProposedIndexPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:targetIndexPathForMoveOfItemFromOriginalIndexPath:atCurrentIndexPath:toProposedIndexPath:)"
        )
    )]
    fn collection_view_target_index_path_for_move_of_item_from_original_index_path_at_current_index_path_to_proposed_index_path(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        original_index_path: IndexPath,
        current_index_path: IndexPath,
        proposed_index_path: IndexPath,
    ) -> IndexPath {
        let _ = (
            collection_view,
            original_index_path,
            current_index_path,
            proposed_index_path,
        );
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:transitionLayoutForOldLayout:newLayout:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:transitionLayoutForOldLayout:newLayout:)"
        )
    )]
    fn collection_view_transition_layout_for_old_layout_new_layout(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        from_layout: UiCollectionViewLayout,
        to_layout: UiCollectionViewLayout,
    ) -> UiCollectionViewTransitionLayout {
        let _ = (collection_view, from_layout, to_layout);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:willDisplayContextMenu:animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:willDisplayContextMenu:animator:)")
    )]
    fn collection_view_will_display_context_menu_animator(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        configuration: UiContextMenuConfiguration,
        animator: Option<AnyUiContextMenuInteractionAnimating>,
    ) {
        let _ = (collection_view, configuration, animator);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:willDisplay:forItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:willDisplay:forItemAt:)")
    )]
    fn collection_view_will_display_for_item_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        cell: UiCollectionViewCell,
        index_path: IndexPath,
    ) {
        let _ = (collection_view, cell, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:willDisplaySupplementaryView:forElementKind:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:willDisplaySupplementaryView:forElementKind:at:)"
        )
    )]
    fn collection_view_will_display_supplementary_view_for_element_kind_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        view: UiCollectionReusableView,
        element_kind: String,
        index_path: IndexPath,
    ) {
        let _ = (collection_view, view, element_kind, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:willEndContextMenuInteraction:animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:willEndContextMenuInteraction:animator:)"
        )
    )]
    fn collection_view_will_end_context_menu_interaction_animator(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        configuration: UiContextMenuConfiguration,
        animator: Option<AnyUiContextMenuInteractionAnimating>,
    ) {
        let _ = (collection_view, configuration, animator);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.collectionView(_:willPerformPreviewActionForMenuWith:animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:willPerformPreviewActionForMenuWith:animator:)"
        )
    )]
    fn collection_view_will_perform_preview_action_for_menu_with_animator(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        configuration: UiContextMenuConfiguration,
        animator: AnyUiContextMenuInteractionCommitAnimating,
    ) {
        let _ = (collection_view, configuration, animator);
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.indexPathForPreferredFocusedView(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "indexPathForPreferredFocusedView(in:)")
    )]
    fn index_path_for_preferred_focused_view(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
    ) -> Option<IndexPath> {
        let _ = collection_view;
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.scrollViewDidChangeAdjustedContentInset(_:)`.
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

    /// `UIKit.UICollectionViewDelegateFlowLayout.scrollViewDidEndDecelerating(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidEndDecelerating(_:)")
    )]
    fn scroll_view_did_end_decelerating(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.scrollViewDidEndDragging(_:willDecelerate:)`.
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

    /// `UIKit.UICollectionViewDelegateFlowLayout.scrollViewDidEndScrollingAnimation(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidEndScrollingAnimation(_:)")
    )]
    fn scroll_view_did_end_scrolling_animation(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.scrollViewDidScroll(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidScroll(_:)")
    )]
    fn scroll_view_did_scroll(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.scrollViewDidScrollToTop(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidScrollToTop(_:)")
    )]
    fn scroll_view_did_scroll_to_top(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.scrollViewDidZoom(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "scrollViewDidZoom(_:)"))]
    fn scroll_view_did_zoom(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.scrollViewShouldScrollToTop(_:)`.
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

    /// `UIKit.UICollectionViewDelegateFlowLayout.scrollViewWillBeginDecelerating(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewWillBeginDecelerating(_:)")
    )]
    fn scroll_view_will_begin_decelerating(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.scrollViewWillBeginDragging(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewWillBeginDragging(_:)")
    )]
    fn scroll_view_will_begin_dragging(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UICollectionViewDelegateFlowLayout.scrollViewWillBeginZooming(_:with:)`.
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

    /// `UIKit.UICollectionViewDelegateFlowLayout.viewForZooming(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "viewForZooming(in:)"))]
    fn view_for_zooming(&self, main: MainThread, scroll_view: UiScrollView) -> Option<UiView> {
        let _ = scroll_view;
        main.never()
    }
}
