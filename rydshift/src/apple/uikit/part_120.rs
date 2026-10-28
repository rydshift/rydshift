// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionViewController {
    /// `UIKit.UICollectionViewController.collectionView(_:targetIndexPathForMoveOfItemFromOriginalIndexPath:atCurrentIndexPath:toProposedIndexPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "collectionView(_:targetIndexPathForMoveOfItemFromOriginalIndexPath:atCurrentIndexPath:toProposedIndexPath:)"
        )
    )]
    pub fn collection_view_target_index_path_for_move_of_item_from_original_index_path_at_current_index_path_to_proposed_index_path(
        &self,
        collection_view: &UiCollectionView,
        original_index_path: &IndexPath,
        current_index_path: &IndexPath,
        proposed_index_path: &IndexPath,
    ) -> IndexPath {
        let _ = (
            collection_view,
            original_index_path,
            current_index_path,
            proposed_index_path,
        );
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:targetContentOffsetForProposedContentOffset:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "collectionView(_:targetContentOffsetForProposedContentOffset:)"
        )
    )]
    pub fn collection_view_target_content_offset_for_proposed_content_offset(
        &self,
        collection_view: &UiCollectionView,
        proposed_content_offset: CgPoint,
    ) -> CgPoint {
        let _ = (collection_view, proposed_content_offset);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:canEditItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:canEditItemAt:)")
    )]
    pub fn collection_view_can_edit_item_at(
        &self,
        collection_view: &UiCollectionView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (collection_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:shouldSpringLoadItemAt:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:shouldSpringLoadItemAt:with:)")
    )]
    pub fn collection_view_should_spring_load_item_at_with(
        &self,
        collection_view: &UiCollectionView,
        index_path: &IndexPath,
        context: &AnyUiSpringLoadedInteractionContext,
    ) -> bool {
        let _ = (collection_view, index_path, context);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:shouldBeginMultipleSelectionInteractionAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "collectionView(_:shouldBeginMultipleSelectionInteractionAt:)"
        )
    )]
    pub fn collection_view_should_begin_multiple_selection_interaction_at(
        &self,
        collection_view: &UiCollectionView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (collection_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:didBeginMultipleSelectionInteractionAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:didBeginMultipleSelectionInteractionAt:)")
    )]
    pub fn collection_view_did_begin_multiple_selection_interaction_at(
        &self,
        collection_view: &UiCollectionView,
        index_path: &IndexPath,
    ) {
        let _ = (collection_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionViewDidEndMultipleSelectionInteraction(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionViewDidEndMultipleSelectionInteraction(_:)")
    )]
    pub fn collection_view_did_end_multiple_selection_interaction(
        &self,
        collection_view: &UiCollectionView,
    ) {
        let _ = collection_view;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:contextMenuConfigurationForItemsAt:point:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "collectionView(_:contextMenuConfigurationForItemsAt:point:)"
        )
    )]
    pub fn collection_view_context_menu_configuration_for_items_at_point(
        &self,
        collection_view: &UiCollectionView,
        index_paths: &[&IndexPath],
        point: CgPoint,
    ) -> Option<UiContextMenuConfiguration> {
        let _ = (collection_view, index_paths, point);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:contextMenuConfiguration:highlightPreviewForItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "collectionView(_:contextMenuConfiguration:highlightPreviewForItemAt:)"
        )
    )]
    pub fn collection_view_context_menu_configuration_highlight_preview_for_item_at(
        &self,
        collection_view: &UiCollectionView,
        configuration: &UiContextMenuConfiguration,
        index_path: &IndexPath,
    ) -> Option<UiTargetedPreview> {
        let _ = (collection_view, configuration, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:contextMenuConfiguration:dismissalPreviewForItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "collectionView(_:contextMenuConfiguration:dismissalPreviewForItemAt:)"
        )
    )]
    pub fn collection_view_context_menu_configuration_dismissal_preview_for_item_at(
        &self,
        collection_view: &UiCollectionView,
        configuration: &UiContextMenuConfiguration,
        index_path: &IndexPath,
    ) -> Option<UiTargetedPreview> {
        let _ = (collection_view, configuration, index_path);
        match self.absent {}
    }
}
