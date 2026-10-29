// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionView {
    /// Sets `UIKit.UICollectionView.reorderingCadence`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "reorderingCadence", set))]
    pub fn set_reordering_cadence(&self, value: UiCollectionViewReorderingCadence) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.selfSizingInvalidation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selfSizingInvalidation"))]
    pub fn self_sizing_invalidation(&self) -> UiCollectionViewSelfSizingInvalidation {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.selfSizingInvalidation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selfSizingInvalidation", set)
    )]
    pub fn set_self_sizing_invalidation(&self, value: UiCollectionViewSelfSizingInvalidation) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.backgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundView"))]
    pub fn background_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.backgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundView", set))]
    pub fn set_background_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.register(_:forCellWithReuseIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "register(_:forCellWithReuseIdentifier:)")
    )]
    pub fn register_for_cell_with_reuse_identifier(&self, nib: Option<&UiNib>, identifier: &str) {
        let _ = (nib, identifier);
        match self.absent {}
    }

    /// `UIKit.UICollectionView.register(_:forSupplementaryViewOfKind:withReuseIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "register(_:forSupplementaryViewOfKind:withReuseIdentifier:)"
        )
    )]
    pub fn register_for_supplementary_view_of_kind_with_reuse_identifier(
        &self,
        nib: Option<&UiNib>,
        kind: &str,
        identifier: &str,
    ) {
        let _ = (nib, kind, identifier);
        match self.absent {}
    }

    /// `UIKit.UICollectionView.dequeueReusableCell(withReuseIdentifier:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dequeueReusableCell(withReuseIdentifier:for:)")
    )]
    pub fn dequeue_reusable_cell(
        &self,
        identifier: &str,
        index_path: &IndexPath,
    ) -> UiCollectionViewCell {
        let _ = (identifier, index_path);
        match self.absent {}
    }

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
}

impl UiCollectionView {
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
}
