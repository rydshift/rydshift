// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionViewController {
    /// `UIKit.UICollectionViewController.collectionView(_:willPerformPreviewActionForMenuWith:animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "collectionView(_:willPerformPreviewActionForMenuWith:animator:)"
        )
    )]
    pub fn collection_view_will_perform_preview_action_for_menu_with_animator(
        &self,
        collection_view: &UiCollectionView,
        configuration: &UiContextMenuConfiguration,
        animator: &AnyUiContextMenuInteractionCommitAnimating,
    ) {
        let _ = (collection_view, configuration, animator);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:willDisplayContextMenu:animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:willDisplayContextMenu:animator:)")
    )]
    pub fn collection_view_will_display_context_menu_animator(
        &self,
        collection_view: &UiCollectionView,
        configuration: &UiContextMenuConfiguration,
        animator: Option<&AnyUiContextMenuInteractionAnimating>,
    ) {
        let _ = (collection_view, configuration, animator);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:willEndContextMenuInteraction:animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:willEndContextMenuInteraction:animator:)")
    )]
    pub fn collection_view_will_end_context_menu_interaction_animator(
        &self,
        collection_view: &UiCollectionView,
        configuration: &UiContextMenuConfiguration,
        animator: Option<&AnyUiContextMenuInteractionAnimating>,
    ) {
        let _ = (collection_view, configuration, animator);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionView(_:sceneActivationConfigurationForItemAt:point:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "collectionView(_:sceneActivationConfigurationForItemAt:point:)"
        )
    )]
    pub fn collection_view_scene_activation_configuration_for_item_at_point(
        &self,
        collection_view: &UiCollectionView,
        index_path: &IndexPath,
        point: CgPoint,
    ) -> Option<UiWindowSceneActivationConfiguration> {
        let _ = (collection_view, index_path, point);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.scrollViewDidScroll(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollViewDidScroll(_:)"))]
    pub fn scroll_view_did_scroll(&self, scroll_view: &UiScrollView) {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.scrollViewDidZoom(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollViewDidZoom(_:)"))]
    pub fn scroll_view_did_zoom(&self, scroll_view: &UiScrollView) {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.scrollViewWillBeginDragging(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewWillBeginDragging(_:)")
    )]
    pub fn scroll_view_will_begin_dragging(&self, scroll_view: &UiScrollView) {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.scrollViewDidEndDragging(_:willDecelerate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewDidEndDragging(_:willDecelerate:)")
    )]
    pub fn scroll_view_did_end_dragging(&self, scroll_view: &UiScrollView, decelerate: bool) {
        let _ = (scroll_view, decelerate);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.scrollViewWillBeginDecelerating(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewWillBeginDecelerating(_:)")
    )]
    pub fn scroll_view_will_begin_decelerating(&self, scroll_view: &UiScrollView) {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.scrollViewDidEndDecelerating(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewDidEndDecelerating(_:)")
    )]
    pub fn scroll_view_did_end_decelerating(&self, scroll_view: &UiScrollView) {
        let _ = scroll_view;
        match self.absent {}
    }
}

impl UiCollectionViewController {
    /// `UIKit.UICollectionViewController.scrollViewDidEndScrollingAnimation(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewDidEndScrollingAnimation(_:)")
    )]
    pub fn scroll_view_did_end_scrolling_animation(&self, scroll_view: &UiScrollView) {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.viewForZooming(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewForZooming(in:)"))]
    pub fn view_for_zooming(&self, scroll_view: &UiScrollView) -> Option<UiView> {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.scrollViewWillBeginZooming(_:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewWillBeginZooming(_:with:)")
    )]
    pub fn scroll_view_will_begin_zooming(
        &self,
        scroll_view: &UiScrollView,
        view: Option<&UiView>,
    ) {
        let _ = (scroll_view, view);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.scrollViewDidEndZooming(_:with:atScale:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewDidEndZooming(_:with:atScale:)")
    )]
    pub fn scroll_view_did_end_zooming(
        &self,
        scroll_view: &UiScrollView,
        view: Option<&UiView>,
        scale: f64,
    ) {
        let _ = (scroll_view, view, scale);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.scrollViewShouldScrollToTop(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewShouldScrollToTop(_:)")
    )]
    pub fn scroll_view_should_scroll_to_top(&self, scroll_view: &UiScrollView) -> bool {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.scrollViewDidScrollToTop(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewDidScrollToTop(_:)")
    )]
    pub fn scroll_view_did_scroll_to_top(&self, scroll_view: &UiScrollView) {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.scrollViewDidChangeAdjustedContentInset(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewDidChangeAdjustedContentInset(_:)")
    )]
    pub fn scroll_view_did_change_adjusted_content_inset(&self, scroll_view: &UiScrollView) {
        let _ = scroll_view;
        match self.absent {}
    }
}

/// `any UIKit.UICollectionViewDataSource`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UICollectionViewDataSource", main_actor)
)]
pub struct AnyUiCollectionViewDataSource {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiCollectionViewDataSource {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiCollectionViewDataSource {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiCollectionViewDataSource) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiCollectionViewDataSource {
    /// An object that conforms to `UIKit.UICollectionViewDataSource` by `value`'s impl of `UiCollectionViewDataSource`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiCollectionViewDataSource>(
        main: MainThread,
        value: T,
    ) -> AnyUiCollectionViewDataSource {
        let _ = value;
        main.never()
    }
}
