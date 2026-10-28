// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionViewLayout {
    /// `UIKit.UICollectionViewLayout.finalLayoutAttributesForDisappearingSupplementaryElement(ofKind:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "finalLayoutAttributesForDisappearingSupplementaryElement(ofKind:at:)"
        )
    )]
    pub fn final_layout_attributes_for_disappearing_supplementary_element(
        &self,
        element_kind: &str,
        element_index_path: &IndexPath,
    ) -> Option<UiCollectionViewLayoutAttributes> {
        let _ = (element_kind, element_index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.initialLayoutAttributesForAppearingDecorationElement(ofKind:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "initialLayoutAttributesForAppearingDecorationElement(ofKind:at:)"
        )
    )]
    pub fn initial_layout_attributes_for_appearing_decoration_element(
        &self,
        element_kind: &str,
        decoration_index_path: &IndexPath,
    ) -> Option<UiCollectionViewLayoutAttributes> {
        let _ = (element_kind, decoration_index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.finalLayoutAttributesForDisappearingDecorationElement(ofKind:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "finalLayoutAttributesForDisappearingDecorationElement(ofKind:at:)"
        )
    )]
    pub fn final_layout_attributes_for_disappearing_decoration_element(
        &self,
        element_kind: &str,
        decoration_index_path: &IndexPath,
    ) -> Option<UiCollectionViewLayoutAttributes> {
        let _ = (element_kind, decoration_index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.indexPathsToDeleteForSupplementaryView(ofKind:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexPathsToDeleteForSupplementaryView(ofKind:)")
    )]
    pub fn index_paths_to_delete_for_supplementary_view(
        &self,
        element_kind: &str,
    ) -> Vec<IndexPath> {
        let _ = element_kind;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.indexPathsToDeleteForDecorationView(ofKind:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexPathsToDeleteForDecorationView(ofKind:)")
    )]
    pub fn index_paths_to_delete_for_decoration_view(&self, element_kind: &str) -> Vec<IndexPath> {
        let _ = element_kind;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.indexPathsToInsertForSupplementaryView(ofKind:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexPathsToInsertForSupplementaryView(ofKind:)")
    )]
    pub fn index_paths_to_insert_for_supplementary_view(
        &self,
        element_kind: &str,
    ) -> Vec<IndexPath> {
        let _ = element_kind;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.indexPathsToInsertForDecorationView(ofKind:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexPathsToInsertForDecorationView(ofKind:)")
    )]
    pub fn index_paths_to_insert_for_decoration_view(&self, element_kind: &str) -> Vec<IndexPath> {
        let _ = element_kind;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.targetIndexPath(forInteractivelyMovingItem:withPosition:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "targetIndexPath(forInteractivelyMovingItem:withPosition:)")
    )]
    pub fn target_index_path(
        &self,
        previous_index_path: &IndexPath,
        position: CgPoint,
    ) -> IndexPath {
        let _ = (previous_index_path, position);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.layoutAttributesForInteractivelyMovingItem(at:withTargetPosition:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "layoutAttributesForInteractivelyMovingItem(at:withTargetPosition:)"
        )
    )]
    pub fn layout_attributes_for_interactively_moving_item(
        &self,
        index_path: &IndexPath,
        position: CgPoint,
    ) -> UiCollectionViewLayoutAttributes {
        let _ = (index_path, position);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.invalidationContext(forInteractivelyMovingItems:withTargetPosition:previousIndexPaths:previousPosition:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "invalidationContext(forInteractivelyMovingItems:withTargetPosition:previousIndexPaths:previousPosition:)"
        )
    )]
    pub fn invalidation_context_for_interactively_moving_items_with_target_position_previous_index_paths_previous_position(
        &self,
        target_index_paths: &[&IndexPath],
        target_position: CgPoint,
        previous_index_paths: &[&IndexPath],
        previous_position: CgPoint,
    ) -> UiCollectionViewLayoutInvalidationContext {
        let _ = (
            target_index_paths,
            target_position,
            previous_index_paths,
            previous_position,
        );
        match self.absent {}
    }
}

impl UiCollectionViewLayout {
    /// `UIKit.UICollectionViewLayout.invalidationContextForEndingInteractiveMovementOfItems(toFinalIndexPaths:previousIndexPaths:movementCancelled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "invalidationContextForEndingInteractiveMovementOfItems(toFinalIndexPaths:previousIndexPaths:movementCancelled:)"
        )
    )]
    pub fn invalidation_context_for_ending_interactive_movement_of_items(
        &self,
        index_paths: &[&IndexPath],
        previous_index_paths: &[&IndexPath],
        movement_cancelled: bool,
    ) -> UiCollectionViewLayoutInvalidationContext {
        let _ = (index_paths, previous_index_paths, movement_cancelled);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `UIKit.UICollectionViewLayoutAttributes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICollectionViewLayoutAttributes", main_actor)
)]
pub struct UiCollectionViewLayoutAttributes {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewLayoutAttributes {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewLayoutAttributes {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionViewLayoutAttributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewLayoutAttributes> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewLayoutAttributes) -> bool {
        let _ = other;
        match self.absent {}
    }
}
