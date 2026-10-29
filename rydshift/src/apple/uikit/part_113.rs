// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionView {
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
        scroll_position: UiCollectionViewScrollPosition,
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

    /// `UIKit.UICollectionView.reloadSections(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadSections(_:)"))]
    pub fn reload_sections(&self, sections: &IndexSet) {
        let _ = sections;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.insertItems(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertItems(at:)"))]
    pub fn insert_items(&self, index_paths: &[&IndexPath]) {
        let _ = index_paths;
        match self.absent {}
    }
}

impl UiCollectionView {
    /// `UIKit.UICollectionView.deleteItems(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteItems(at:)"))]
    pub fn delete_items(&self, index_paths: &[&IndexPath]) {
        let _ = index_paths;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.moveItem(at:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveItem(at:to:)"))]
    pub fn move_item(&self, index_path: &IndexPath, new_index_path: &IndexPath) {
        let _ = (index_path, new_index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionView.reloadItems(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadItems(at:)"))]
    pub fn reload_items(&self, index_paths: &[&IndexPath]) {
        let _ = index_paths;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.reconfigureItems(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reconfigureItems(at:)"))]
    pub fn reconfigure_items(&self, index_paths: &[&IndexPath]) {
        let _ = index_paths;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.beginInteractiveMovementForItem(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "beginInteractiveMovementForItem(at:)")
    )]
    pub fn begin_interactive_movement_for_item(&self, index_path: &IndexPath) -> bool {
        let _ = index_path;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.updateInteractiveMovementTargetPosition(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateInteractiveMovementTargetPosition(_:)")
    )]
    pub fn update_interactive_movement_target_position(&self, target_position: CgPoint) {
        let _ = target_position;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.endInteractiveMovement()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endInteractiveMovement()"))]
    pub fn end_interactive_movement(&self) {
        match self.absent {}
    }

    /// `UIKit.UICollectionView.cancelInteractiveMovement()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancelInteractiveMovement()"))]
    pub fn cancel_interactive_movement(&self) {
        match self.absent {}
    }

    /// `UIKit.UICollectionView.remembersLastFocusedIndexPath`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "remembersLastFocusedIndexPath")
    )]
    pub fn remembers_last_focused_index_path(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.remembersLastFocusedIndexPath`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "remembersLastFocusedIndexPath", set)
    )]
    pub fn set_remembers_last_focused_index_path(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
