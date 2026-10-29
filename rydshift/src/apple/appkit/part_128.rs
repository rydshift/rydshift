// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsCollectionViewLayout {
    /// `AppKit.NSCollectionViewLayout.prepareForTransition(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepareForTransition(to:)"))]
    pub fn prepare_for_transition_to(&self, new_layout: &NsCollectionViewLayout) {
        let _ = new_layout;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayout.prepareForTransition(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepareForTransition(from:)"))]
    pub fn prepare_for_transition_from(&self, old_layout: &NsCollectionViewLayout) {
        let _ = old_layout;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayout.finalizeLayoutTransition()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "finalizeLayoutTransition()"))]
    pub fn finalize_layout_transition(&self) {
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayout.initialLayoutAttributesForAppearingItem(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "initialLayoutAttributesForAppearingItem(at:)")
    )]
    pub fn initial_layout_attributes_for_appearing_item(
        &self,
        item_index_path: &IndexPath,
    ) -> Option<NsCollectionViewLayoutAttributes> {
        let _ = item_index_path;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayout.finalLayoutAttributesForDisappearingItem(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "finalLayoutAttributesForDisappearingItem(at:)")
    )]
    pub fn final_layout_attributes_for_disappearing_item(
        &self,
        item_index_path: &IndexPath,
    ) -> Option<NsCollectionViewLayoutAttributes> {
        let _ = item_index_path;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayout.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCollectionViewLayout {
        main.never()
    }

    /// `AppKit.NSCollectionViewLayout.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSCollectionViewLayoutAttributes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionViewLayoutAttributes", main_actor)
)]
pub struct NsCollectionViewLayoutAttributes {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionViewLayoutAttributes {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionViewLayoutAttributes {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionViewLayoutAttributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionViewLayoutAttributes> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionViewLayoutAttributes) -> bool {
        let _ = other;
        match self.absent {}
    }
}
