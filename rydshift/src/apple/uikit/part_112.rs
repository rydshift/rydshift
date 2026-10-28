// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionView {
    /// `UIKit.UICollectionView.dequeueReusableSupplementaryView(ofKind:withReuseIdentifier:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "dequeueReusableSupplementaryView(ofKind:withReuseIdentifier:for:)"
        )
    )]
    pub fn dequeue_reusable_supplementary_view(
        &self,
        element_kind: &str,
        identifier: &str,
        index_path: &IndexPath,
    ) -> UiCollectionReusableView {
        let _ = (element_kind, identifier, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionView.allowsSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsSelection"))]
    pub fn allows_selection(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.allowsSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsSelection", set))]
    pub fn set_allows_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.allowsMultipleSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsMultipleSelection"))]
    pub fn allows_multiple_selection(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.allowsMultipleSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsMultipleSelection", set)
    )]
    pub fn set_allows_multiple_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.indexPathsForSelectedItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "indexPathsForSelectedItems")
    )]
    pub fn index_paths_for_selected_items(&self) -> Option<Vec<IndexPath>> {
        match self.absent {}
    }

    /// `UIKit.UICollectionView.selectItem(at:animated:scrollPosition:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "selectItem(at:animated:scrollPosition:)")
    )]
    pub fn select_item(
        &self,
        index_path: Option<&IndexPath>,
        animated: bool,
        scroll_position: UiCollectionViewScrollPosition,
    ) {
        let _ = (index_path, animated, scroll_position);
        match self.absent {}
    }

    /// `UIKit.UICollectionView.deselectItem(at:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deselectItem(at:animated:)"))]
    pub fn deselect_item(&self, index_path: &IndexPath, animated: bool) {
        let _ = (index_path, animated);
        match self.absent {}
    }

    /// `UIKit.UICollectionView.hasUncommittedUpdates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasUncommittedUpdates"))]
    pub fn has_uncommitted_updates(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UICollectionView.reloadData()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadData()"))]
    pub fn reload_data(&self) {
        match self.absent {}
    }
}

impl UiCollectionView {
    /// `UIKit.UICollectionView.setCollectionViewLayout(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setCollectionViewLayout(_:animated:)")
    )]
    pub fn set_collection_view_layout_animated(
        &self,
        layout: &UiCollectionViewLayout,
        animated: bool,
    ) {
        let _ = (layout, animated);
        match self.absent {}
    }

    /// `UIKit.UICollectionView.finishInteractiveTransition()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "finishInteractiveTransition()")
    )]
    pub fn finish_interactive_transition(&self) {
        match self.absent {}
    }

    /// `UIKit.UICollectionView.cancelInteractiveTransition()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "cancelInteractiveTransition()")
    )]
    pub fn cancel_interactive_transition(&self) {
        match self.absent {}
    }

    /// `UIKit.UICollectionView.numberOfSections`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfSections"))]
    pub fn number_of_sections(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UICollectionView.numberOfItems(inSection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "numberOfItems(inSection:)"))]
    pub fn number_of_items(&self, section: isize) -> isize {
        let _ = section;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.layoutAttributesForItem(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "layoutAttributesForItem(at:)")
    )]
    pub fn layout_attributes_for_item(
        &self,
        index_path: &IndexPath,
    ) -> Option<UiCollectionViewLayoutAttributes> {
        let _ = index_path;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.layoutAttributesForSupplementaryElement(ofKind:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "layoutAttributesForSupplementaryElement(ofKind:at:)")
    )]
    pub fn layout_attributes_for_supplementary_element(
        &self,
        kind: &str,
        index_path: &IndexPath,
    ) -> Option<UiCollectionViewLayoutAttributes> {
        let _ = (kind, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionView.indexPathForItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexPathForItem(at:)"))]
    pub fn index_path_for_item(&self, point: CgPoint) -> Option<IndexPath> {
        let _ = point;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.indexPath(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexPath(for:)"))]
    pub fn index_path_for(&self, cell: &UiCollectionViewCell) -> Option<IndexPath> {
        let _ = cell;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.indexPath(forSupplementaryView:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexPath(forSupplementaryView:)")
    )]
    pub fn index_path_for_supplementary_view(
        &self,
        supplementary_view: &UiCollectionReusableView,
    ) -> Option<IndexPath> {
        let _ = supplementary_view;
        match self.absent {}
    }
}
