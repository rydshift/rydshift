// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionViewController {
    /// `UIKit.UICollectionViewController.installsStandardGestureForInteractiveMovement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "installsStandardGestureForInteractiveMovement")
    )]
    pub fn installs_standard_gesture_for_interactive_movement(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewController.installsStandardGestureForInteractiveMovement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "installsStandardGestureForInteractiveMovement", set)
    )]
    pub fn set_installs_standard_gesture_for_interactive_movement(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCollectionViewController {
        main.never()
    }

    /// `UIKit.UICollectionViewController.collectionView(_:numberOfItemsInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:numberOfItemsInSection:)")
    )]
    pub fn collection_view_number_of_items_in_section(
        &self,
        collection_view: &UiCollectionView,
        section: isize,
    ) -> isize {
        let _ = (collection_view, section);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:cellForItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:cellForItemAt:)")
    )]
    pub fn collection_view_cell_for_item_at(
        &self,
        collection_view: &UiCollectionView,
        index_path: &IndexPath,
    ) -> UiCollectionViewCell {
        let _ = (collection_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.numberOfSections(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "numberOfSections(in:)"))]
    pub fn number_of_sections(&self, collection_view: &UiCollectionView) -> isize {
        let _ = collection_view;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:viewForSupplementaryElementOfKind:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:viewForSupplementaryElementOfKind:at:)")
    )]
    pub fn collection_view_view_for_supplementary_element_of_kind_at(
        &self,
        collection_view: &UiCollectionView,
        kind: &str,
        index_path: &IndexPath,
    ) -> UiCollectionReusableView {
        let _ = (collection_view, kind, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:canMoveItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:canMoveItemAt:)")
    )]
    pub fn collection_view_can_move_item_at(
        &self,
        collection_view: &UiCollectionView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (collection_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:moveItemAt:to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:moveItemAt:to:)")
    )]
    pub fn collection_view_move_item_at_to(
        &self,
        collection_view: &UiCollectionView,
        source_index_path: &IndexPath,
        destination_index_path: &IndexPath,
    ) {
        let _ = (collection_view, source_index_path, destination_index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.indexTitles(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexTitles(for:)"))]
    pub fn index_titles(&self, collection_view: &UiCollectionView) -> Option<Vec<String>> {
        let _ = collection_view;
        match self.absent {}
    }
}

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
