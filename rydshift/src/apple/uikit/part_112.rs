// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionView {
    /// `UIKit.UICollectionView.init(frame:collectionViewLayout:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(frame:collectionViewLayout:)")
    )]
    pub fn with_frame_collection_view_layout(
        main: MainThread,
        frame: CgRect,
        layout: &UiCollectionViewLayout,
    ) -> UiCollectionView {
        let _ = (frame, layout);
        main.never()
    }

    /// `UIKit.UICollectionView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiCollectionView> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UICollectionView.collectionViewLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collectionViewLayout"))]
    pub fn collection_view_layout(&self) -> UiCollectionViewLayout {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.collectionViewLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collectionViewLayout", set))]
    pub fn set_collection_view_layout(&self, value: &UiCollectionViewLayout) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiCollectionViewDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiCollectionViewDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.dataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataSource"))]
    pub fn data_source(&self) -> Option<AnyUiCollectionViewDataSource> {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.dataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataSource", set))]
    pub fn set_data_source(&self, value: Option<&AnyUiCollectionViewDataSource>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.prefetchDataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefetchDataSource"))]
    pub fn prefetch_data_source(&self) -> Option<AnyUiCollectionViewDataSourcePrefetching> {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.prefetchDataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefetchDataSource", set))]
    pub fn set_prefetch_data_source(
        &self,
        value: Option<&AnyUiCollectionViewDataSourcePrefetching>,
    ) {
        let _ = value;
        match self.absent {}
    }
}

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
