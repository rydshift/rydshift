// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionView {
    /// `UIKit.UICollectionView.isPrefetchingEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPrefetchingEnabled"))]
    pub fn is_prefetching_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.isPrefetchingEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPrefetchingEnabled", set))]
    pub fn set_is_prefetching_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.dragDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dragDelegate"))]
    pub fn drag_delegate(&self) -> Option<AnyUiCollectionViewDragDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.dragDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dragDelegate", set))]
    pub fn set_drag_delegate(&self, value: Option<&AnyUiCollectionViewDragDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.dropDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dropDelegate"))]
    pub fn drop_delegate(&self) -> Option<AnyUiCollectionViewDropDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.dropDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dropDelegate", set))]
    pub fn set_drop_delegate(&self, value: Option<&AnyUiCollectionViewDropDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.dragInteractionEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dragInteractionEnabled"))]
    pub fn drag_interaction_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.dragInteractionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "dragInteractionEnabled", set)
    )]
    pub fn set_drag_interaction_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.contextMenuInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contextMenuInteraction"))]
    pub fn context_menu_interaction(&self) -> Option<UiContextMenuInteraction> {
        match self.absent {}
    }

    /// `UIKit.UICollectionView.reorderingCadence`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "reorderingCadence"))]
    pub fn reordering_cadence(&self) -> UiCollectionViewReorderingCadence {
        match self.absent {}
    }
}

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
