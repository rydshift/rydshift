// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiCollectionView {
    /// `UIKit.UICollectionView.cellForItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cellForItem(at:)"))]
    pub fn cell_for_item(&self, index_path: &IndexPath) -> Option<UiCollectionViewCell> {
        let _ = index_path;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.visibleCells`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visibleCells"))]
    pub fn visible_cells(&self) -> Vec<UiCollectionViewCell> {
        match self.absent {}
    }

    /// `UIKit.UICollectionView.indexPathsForVisibleItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexPathsForVisibleItems"))]
    pub fn index_paths_for_visible_items(&self) -> Vec<IndexPath> {
        match self.absent {}
    }

    /// `UIKit.UICollectionView.supplementaryView(forElementKind:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "supplementaryView(forElementKind:at:)")
    )]
    pub fn supplementary_view(
        &self,
        element_kind: &str,
        index_path: &IndexPath,
    ) -> Option<UiCollectionReusableView> {
        let _ = (element_kind, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionView.visibleSupplementaryViews(ofKind:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "visibleSupplementaryViews(ofKind:)")
    )]
    pub fn visible_supplementary_views(&self, element_kind: &str) -> Vec<UiCollectionReusableView> {
        let _ = element_kind;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.indexPathsForVisibleSupplementaryElements(ofKind:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexPathsForVisibleSupplementaryElements(ofKind:)")
    )]
    pub fn index_paths_for_visible_supplementary_elements(
        &self,
        element_kind: &str,
    ) -> Vec<IndexPath> {
        let _ = element_kind;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.scrollToItem(at:at:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollToItem(at:at:animated:)")
    )]
    pub fn scroll_to_item(
        &self,
        index_path: &IndexPath,
        scroll_position: &UiCollectionViewScrollPosition,
        animated: bool,
    ) {
        let _ = (index_path, scroll_position, animated);
        match self.absent {}
    }

    /// `UIKit.UICollectionView.insertSections(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertSections(_:)"))]
    pub fn insert_sections(&self, sections: &IndexSet) {
        let _ = sections;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.deleteSections(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteSections(_:)"))]
    pub fn delete_sections(&self, sections: &IndexSet) {
        let _ = sections;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.moveSection(_:toSection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveSection(_:toSection:)"))]
    pub fn move_section(&self, section: isize, new_section: isize) {
        let _ = (section, new_section);
        match self.absent {}
    }
}
