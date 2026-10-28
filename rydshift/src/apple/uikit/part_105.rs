// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionViewController {
    /// `UIKit.UICollectionViewController.collectionView(_:willDisplay:forItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:willDisplay:forItemAt:)")
    )]
    pub fn collection_view_will_display_for_item_at(
        &self,
        collection_view: &UiCollectionView,
        cell: &UiCollectionViewCell,
        index_path: &IndexPath,
    ) {
        let _ = (collection_view, cell, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:willDisplaySupplementaryView:forElementKind:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "collectionView(_:willDisplaySupplementaryView:forElementKind:at:)"
        )
    )]
    pub fn collection_view_will_display_supplementary_view_for_element_kind_at(
        &self,
        collection_view: &UiCollectionView,
        view: &UiCollectionReusableView,
        element_kind: &str,
        index_path: &IndexPath,
    ) {
        let _ = (collection_view, view, element_kind, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:didEndDisplaying:forItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:didEndDisplaying:forItemAt:)")
    )]
    pub fn collection_view_did_end_displaying_for_item_at(
        &self,
        collection_view: &UiCollectionView,
        cell: &UiCollectionViewCell,
        index_path: &IndexPath,
    ) {
        let _ = (collection_view, cell, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:didEndDisplayingSupplementaryView:forElementOfKind:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "collectionView(_:didEndDisplayingSupplementaryView:forElementOfKind:at:)"
        )
    )]
    pub fn collection_view_did_end_displaying_supplementary_view_for_element_of_kind_at(
        &self,
        collection_view: &UiCollectionView,
        view: &UiCollectionReusableView,
        element_kind: &str,
        index_path: &IndexPath,
    ) {
        let _ = (collection_view, view, element_kind, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:transitionLayoutForOldLayout:newLayout:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:transitionLayoutForOldLayout:newLayout:)")
    )]
    pub fn collection_view_transition_layout_for_old_layout_new_layout(
        &self,
        collection_view: &UiCollectionView,
        from_layout: &UiCollectionViewLayout,
        to_layout: &UiCollectionViewLayout,
    ) -> UiCollectionViewTransitionLayout {
        let _ = (collection_view, from_layout, to_layout);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:canFocusItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:canFocusItemAt:)")
    )]
    pub fn collection_view_can_focus_item_at(
        &self,
        collection_view: &UiCollectionView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (collection_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:shouldUpdateFocusIn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:shouldUpdateFocusIn:)")
    )]
    pub fn collection_view_should_update_focus_in(
        &self,
        collection_view: &UiCollectionView,
        context: &UiCollectionViewFocusUpdateContext,
    ) -> bool {
        let _ = (collection_view, context);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:didUpdateFocusIn:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:didUpdateFocusIn:with:)")
    )]
    pub fn collection_view_did_update_focus_in_with(
        &self,
        collection_view: &UiCollectionView,
        context: &UiCollectionViewFocusUpdateContext,
        coordinator: &UiFocusAnimationCoordinator,
    ) {
        let _ = (collection_view, context, coordinator);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.indexPathForPreferredFocusedView(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexPathForPreferredFocusedView(in:)")
    )]
    pub fn index_path_for_preferred_focused_view(
        &self,
        collection_view: &UiCollectionView,
    ) -> Option<IndexPath> {
        let _ = collection_view;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:selectionFollowsFocusForItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:selectionFollowsFocusForItemAt:)")
    )]
    pub fn collection_view_selection_follows_focus_for_item_at(
        &self,
        collection_view: &UiCollectionView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (collection_view, index_path);
        match self.absent {}
    }
}
