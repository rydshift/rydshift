// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionViewLayout {
    /// `UIKit.UICollectionViewLayout.layoutAttributesForDecorationView(ofKind:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "layoutAttributesForDecorationView(ofKind:at:)")
    )]
    pub fn layout_attributes_for_decoration_view(
        &self,
        element_kind: &str,
        index_path: &IndexPath,
    ) -> Option<UiCollectionViewLayoutAttributes> {
        let _ = (element_kind, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.shouldInvalidateLayout(forBoundsChange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "shouldInvalidateLayout(forBoundsChange:)")
    )]
    pub fn should_invalidate_layout_for_bounds_change(&self, new_bounds: CgRect) -> bool {
        let _ = new_bounds;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.invalidationContext(forBoundsChange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidationContext(forBoundsChange:)")
    )]
    pub fn invalidation_context_for_bounds_change(
        &self,
        new_bounds: CgRect,
    ) -> UiCollectionViewLayoutInvalidationContext {
        let _ = new_bounds;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.shouldInvalidateLayout(forPreferredLayoutAttributes:withOriginalAttributes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "shouldInvalidateLayout(forPreferredLayoutAttributes:withOriginalAttributes:)"
        )
    )]
    pub fn should_invalidate_layout_for_preferred_layout_attributes_with_original_attributes(
        &self,
        preferred_attributes: &UiCollectionViewLayoutAttributes,
        original_attributes: &UiCollectionViewLayoutAttributes,
    ) -> bool {
        let _ = (preferred_attributes, original_attributes);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.invalidationContext(forPreferredLayoutAttributes:withOriginalAttributes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "invalidationContext(forPreferredLayoutAttributes:withOriginalAttributes:)"
        )
    )]
    pub fn invalidation_context_for_preferred_layout_attributes_with_original_attributes(
        &self,
        preferred_attributes: &UiCollectionViewLayoutAttributes,
        original_attributes: &UiCollectionViewLayoutAttributes,
    ) -> UiCollectionViewLayoutInvalidationContext {
        let _ = (preferred_attributes, original_attributes);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.targetContentOffset(forProposedContentOffset:withScrollingVelocity:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "targetContentOffset(forProposedContentOffset:withScrollingVelocity:)"
        )
    )]
    pub fn target_content_offset_for_proposed_content_offset_with_scrolling_velocity(
        &self,
        proposed_content_offset: CgPoint,
        velocity: CgPoint,
    ) -> CgPoint {
        let _ = (proposed_content_offset, velocity);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.targetContentOffset(forProposedContentOffset:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "targetContentOffset(forProposedContentOffset:)")
    )]
    pub fn target_content_offset_for_proposed_content_offset(
        &self,
        proposed_content_offset: CgPoint,
    ) -> CgPoint {
        let _ = proposed_content_offset;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.collectionViewContentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collectionViewContentSize"))]
    pub fn collection_view_content_size(&self) -> CgSize {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.developmentLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "developmentLayoutDirection")
    )]
    pub fn development_layout_direction(&self) -> UiUserInterfaceLayoutDirection {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.flipsHorizontallyInOppositeLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "flipsHorizontallyInOppositeLayoutDirection")
    )]
    pub fn flips_horizontally_in_opposite_layout_direction(&self) -> bool {
        match self.absent {}
    }
}

impl UiCollectionViewLayout {
    /// `UIKit.UICollectionViewLayout.prepare(forCollectionViewUpdates:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "prepare(forCollectionViewUpdates:)")
    )]
    pub fn prepare_for_collection_view_updates(
        &self,
        update_items: &[&UiCollectionViewUpdateItem],
    ) {
        let _ = update_items;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.finalizeCollectionViewUpdates()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "finalizeCollectionViewUpdates()")
    )]
    pub fn finalize_collection_view_updates(&self) {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.prepare(forAnimatedBoundsChange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "prepare(forAnimatedBoundsChange:)")
    )]
    pub fn prepare_for_animated_bounds_change(&self, old_bounds: CgRect) {
        let _ = old_bounds;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.finalizeAnimatedBoundsChange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "finalizeAnimatedBoundsChange()")
    )]
    pub fn finalize_animated_bounds_change(&self) {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.prepareForTransition(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepareForTransition(to:)"))]
    pub fn prepare_for_transition_to(&self, new_layout: &UiCollectionViewLayout) {
        let _ = new_layout;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.prepareForTransition(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepareForTransition(from:)"))]
    pub fn prepare_for_transition_from(&self, old_layout: &UiCollectionViewLayout) {
        let _ = old_layout;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.finalizeLayoutTransition()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "finalizeLayoutTransition()"))]
    pub fn finalize_layout_transition(&self) {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.initialLayoutAttributesForAppearingItem(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "initialLayoutAttributesForAppearingItem(at:)")
    )]
    pub fn initial_layout_attributes_for_appearing_item(
        &self,
        item_index_path: &IndexPath,
    ) -> Option<UiCollectionViewLayoutAttributes> {
        let _ = item_index_path;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.finalLayoutAttributesForDisappearingItem(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "finalLayoutAttributesForDisappearingItem(at:)")
    )]
    pub fn final_layout_attributes_for_disappearing_item(
        &self,
        item_index_path: &IndexPath,
    ) -> Option<UiCollectionViewLayoutAttributes> {
        let _ = item_index_path;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.initialLayoutAttributesForAppearingSupplementaryElement(ofKind:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "initialLayoutAttributesForAppearingSupplementaryElement(ofKind:at:)"
        )
    )]
    pub fn initial_layout_attributes_for_appearing_supplementary_element(
        &self,
        element_kind: &str,
        element_index_path: &IndexPath,
    ) -> Option<UiCollectionViewLayoutAttributes> {
        let _ = (element_kind, element_index_path);
        match self.absent {}
    }
}
