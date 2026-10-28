// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionViewLayoutInvalidationContext {
    /// `UIKit.UICollectionViewLayoutInvalidationContext.invalidateEverything`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "invalidateEverything"))]
    pub fn invalidate_everything(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayoutInvalidationContext.invalidateDataSourceCounts`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "invalidateDataSourceCounts")
    )]
    pub fn invalidate_data_source_counts(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayoutInvalidationContext.invalidateItems(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateItems(at:)"))]
    pub fn invalidate_items(&self, index_paths: &[&IndexPath]) {
        let _ = index_paths;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayoutInvalidationContext.invalidateSupplementaryElements(ofKind:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidateSupplementaryElements(ofKind:at:)")
    )]
    pub fn invalidate_supplementary_elements(
        &self,
        element_kind: &str,
        index_paths: &[&IndexPath],
    ) {
        let _ = (element_kind, index_paths);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayoutInvalidationContext.invalidateDecorationElements(ofKind:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidateDecorationElements(ofKind:at:)")
    )]
    pub fn invalidate_decoration_elements(&self, element_kind: &str, index_paths: &[&IndexPath]) {
        let _ = (element_kind, index_paths);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayoutInvalidationContext.invalidatedItemIndexPaths`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "invalidatedItemIndexPaths"))]
    pub fn invalidated_item_index_paths(&self) -> Option<Vec<IndexPath>> {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayoutInvalidationContext.contentOffsetAdjustment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentOffsetAdjustment"))]
    pub fn content_offset_adjustment(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewLayoutInvalidationContext.contentOffsetAdjustment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentOffsetAdjustment", set)
    )]
    pub fn set_content_offset_adjustment(&self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayoutInvalidationContext.contentSizeAdjustment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentSizeAdjustment"))]
    pub fn content_size_adjustment(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewLayoutInvalidationContext.contentSizeAdjustment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentSizeAdjustment", set)
    )]
    pub fn set_content_size_adjustment(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }
}

impl UiCollectionViewLayoutInvalidationContext {
    /// `UIKit.UICollectionViewLayoutInvalidationContext.previousIndexPathsForInteractivelyMovingItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "previousIndexPathsForInteractivelyMovingItems")
    )]
    pub fn previous_index_paths_for_interactively_moving_items(&self) -> Option<Vec<IndexPath>> {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayoutInvalidationContext.targetIndexPathsForInteractivelyMovingItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "targetIndexPathsForInteractivelyMovingItems")
    )]
    pub fn target_index_paths_for_interactively_moving_items(&self) -> Option<Vec<IndexPath>> {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayoutInvalidationContext.interactiveMovementTarget`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interactiveMovementTarget"))]
    pub fn interactive_movement_target(&self) -> CgPoint {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayoutInvalidationContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCollectionViewLayoutInvalidationContext {
        main.never()
    }
}

/// `UIKit.UICollectionViewListCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICollectionViewListCell", main_actor)
)]
pub struct UiCollectionViewListCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewListCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewListCell {
    /// The value as a `UIKit.UICollectionViewCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_collection_view_cell(&self) -> UiCollectionViewCell {
        match self.absent {}
    }

    /// The value as a `UIKit.UICollectionReusableView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_collection_reusable_view(&self) -> UiCollectionReusableView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionViewListCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewListCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewListCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}
