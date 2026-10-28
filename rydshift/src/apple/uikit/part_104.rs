// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionViewController {
    /// `UIKit.UICollectionViewController.collectionView(_:indexPathForIndexTitle:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:indexPathForIndexTitle:at:)")
    )]
    pub fn collection_view_index_path_for_index_title_at(
        &self,
        collection_view: &UiCollectionView,
        title: &str,
        index: isize,
    ) -> IndexPath {
        let _ = (collection_view, title, index);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:shouldHighlightItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:shouldHighlightItemAt:)")
    )]
    pub fn collection_view_should_highlight_item_at(
        &self,
        collection_view: &UiCollectionView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (collection_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:didHighlightItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:didHighlightItemAt:)")
    )]
    pub fn collection_view_did_highlight_item_at(
        &self,
        collection_view: &UiCollectionView,
        index_path: &IndexPath,
    ) {
        let _ = (collection_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:didUnhighlightItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:didUnhighlightItemAt:)")
    )]
    pub fn collection_view_did_unhighlight_item_at(
        &self,
        collection_view: &UiCollectionView,
        index_path: &IndexPath,
    ) {
        let _ = (collection_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:shouldSelectItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:shouldSelectItemAt:)")
    )]
    pub fn collection_view_should_select_item_at(
        &self,
        collection_view: &UiCollectionView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (collection_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:shouldDeselectItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:shouldDeselectItemAt:)")
    )]
    pub fn collection_view_should_deselect_item_at(
        &self,
        collection_view: &UiCollectionView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (collection_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:didSelectItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:didSelectItemAt:)")
    )]
    pub fn collection_view_did_select_item_at(
        &self,
        collection_view: &UiCollectionView,
        index_path: &IndexPath,
    ) {
        let _ = (collection_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:didDeselectItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:didDeselectItemAt:)")
    )]
    pub fn collection_view_did_deselect_item_at(
        &self,
        collection_view: &UiCollectionView,
        index_path: &IndexPath,
    ) {
        let _ = (collection_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:canPerformPrimaryActionForItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:canPerformPrimaryActionForItemAt:)")
    )]
    pub fn collection_view_can_perform_primary_action_for_item_at(
        &self,
        collection_view: &UiCollectionView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (collection_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:performPrimaryActionForItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:performPrimaryActionForItemAt:)")
    )]
    pub fn collection_view_perform_primary_action_for_item_at(
        &self,
        collection_view: &UiCollectionView,
        index_path: &IndexPath,
    ) {
        let _ = (collection_view, index_path);
        match self.absent {}
    }
}
