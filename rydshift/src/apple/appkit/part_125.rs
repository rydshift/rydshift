// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCollectionViewLayout {
    /// `AppKit.NSCollectionViewLayout.collectionView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collectionView"))]
    pub fn collection_view(&self) -> Option<NsCollectionView> {
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayout.invalidateLayout()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateLayout()"))]
    pub fn invalidate_layout(&self) {
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayout.invalidateLayout(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateLayout(with:)"))]
    pub fn invalidate_layout_with(&self, context: &NsCollectionViewLayoutInvalidationContext) {
        let _ = context;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayout.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsCollectionViewLayout> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSCollectionViewLayout.prepare()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepare()"))]
    pub fn prepare(&self) {
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayout.layoutAttributesForElements(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "layoutAttributesForElements(in:)")
    )]
    pub fn layout_attributes_for_elements(
        &self,
        rect: CgRect,
    ) -> Vec<NsCollectionViewLayoutAttributes> {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayout.layoutAttributesForItem(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "layoutAttributesForItem(at:)")
    )]
    pub fn layout_attributes_for_item(
        &self,
        index_path: &IndexPath,
    ) -> Option<NsCollectionViewLayoutAttributes> {
        let _ = index_path;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayout.layoutAttributesForDropTarget(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "layoutAttributesForDropTarget(at:)")
    )]
    pub fn layout_attributes_for_drop_target(
        &self,
        point_in_collection_view: CgPoint,
    ) -> Option<NsCollectionViewLayoutAttributes> {
        let _ = point_in_collection_view;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayout.layoutAttributesForInterItemGap(before:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "layoutAttributesForInterItemGap(before:)")
    )]
    pub fn layout_attributes_for_inter_item_gap(
        &self,
        index_path: &IndexPath,
    ) -> Option<NsCollectionViewLayoutAttributes> {
        let _ = index_path;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayout.shouldInvalidateLayout(forBoundsChange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "shouldInvalidateLayout(forBoundsChange:)")
    )]
    pub fn should_invalidate_layout_for_bounds_change(&self, new_bounds: CgRect) -> bool {
        let _ = new_bounds;
        match self.absent {}
    }
}

impl NsCollectionViewLayout {
    /// `AppKit.NSCollectionViewLayout.invalidationContext(forBoundsChange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidationContext(forBoundsChange:)")
    )]
    pub fn invalidation_context_for_bounds_change(
        &self,
        new_bounds: CgRect,
    ) -> NsCollectionViewLayoutInvalidationContext {
        let _ = new_bounds;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayout.shouldInvalidateLayout(forPreferredLayoutAttributes:withOriginalAttributes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "shouldInvalidateLayout(forPreferredLayoutAttributes:withOriginalAttributes:)"
        )
    )]
    pub fn should_invalidate_layout_for_preferred_layout_attributes_with_original_attributes(
        &self,
        preferred_attributes: &NsCollectionViewLayoutAttributes,
        original_attributes: &NsCollectionViewLayoutAttributes,
    ) -> bool {
        let _ = (preferred_attributes, original_attributes);
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayout.invalidationContext(forPreferredLayoutAttributes:withOriginalAttributes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "invalidationContext(forPreferredLayoutAttributes:withOriginalAttributes:)"
        )
    )]
    pub fn invalidation_context_for_preferred_layout_attributes_with_original_attributes(
        &self,
        preferred_attributes: &NsCollectionViewLayoutAttributes,
        original_attributes: &NsCollectionViewLayoutAttributes,
    ) -> NsCollectionViewLayoutInvalidationContext {
        let _ = (preferred_attributes, original_attributes);
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayout.targetContentOffset(forProposedContentOffset:withScrollingVelocity:)`.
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

    /// `AppKit.NSCollectionViewLayout.targetContentOffset(forProposedContentOffset:)`.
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

    /// `AppKit.NSCollectionViewLayout.collectionViewContentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collectionViewContentSize"))]
    pub fn collection_view_content_size(&self) -> CgSize {
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayout.prepare(forCollectionViewUpdates:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "prepare(forCollectionViewUpdates:)")
    )]
    pub fn prepare_for_collection_view_updates(
        &self,
        update_items: &[&NsCollectionViewUpdateItem],
    ) {
        let _ = update_items;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayout.finalizeCollectionViewUpdates()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "finalizeCollectionViewUpdates()")
    )]
    pub fn finalize_collection_view_updates(&self) {
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayout.prepare(forAnimatedBoundsChange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "prepare(forAnimatedBoundsChange:)")
    )]
    pub fn prepare_for_animated_bounds_change(&self, old_bounds: CgRect) {
        let _ = old_bounds;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayout.finalizeAnimatedBoundsChange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "finalizeAnimatedBoundsChange()")
    )]
    pub fn finalize_animated_bounds_change(&self) {
        match self.absent {}
    }
}
