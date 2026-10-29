// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCollectionViewItem {
    /// `AppKit.NSCollectionViewItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsCollectionViewItem> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSCollectionViewItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCollectionViewItem {
        main.never()
    }

    /// `AppKit.NSCollectionViewItem.prepareForReuse()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepareForReuse()"))]
    pub fn prepare_for_reuse(&self) {
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewItem.apply(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "apply(_:)"))]
    pub fn apply(&self, layout_attributes: &NsCollectionViewLayoutAttributes) {
        let _ = layout_attributes;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewItem.willTransition(from:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willTransition(from:to:)"))]
    pub fn will_transition(
        &self,
        old_layout: &NsCollectionViewLayout,
        new_layout: &NsCollectionViewLayout,
    ) {
        let _ = (old_layout, new_layout);
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewItem.didTransition(from:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didTransition(from:to:)"))]
    pub fn did_transition(
        &self,
        old_layout: &NsCollectionViewLayout,
        new_layout: &NsCollectionViewLayout,
    ) {
        let _ = (old_layout, new_layout);
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewItem.preferredLayoutAttributesFitting(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "preferredLayoutAttributesFitting(_:)")
    )]
    pub fn preferred_layout_attributes_fitting(
        &self,
        layout_attributes: &NsCollectionViewLayoutAttributes,
    ) -> NsCollectionViewLayoutAttributes {
        let _ = layout_attributes;
        match self.absent {}
    }
}

/// `AppKit.NSCollectionViewItem.HighlightState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSCollectionViewItem.HighlightState")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCollectionViewItemHighlightState(pub isize);

impl NsCollectionViewItemHighlightState {
    /// `AppKit.NSCollectionViewItem.HighlightState.none`.
    pub const NONE: NsCollectionViewItemHighlightState = NsCollectionViewItemHighlightState(0);

    /// `AppKit.NSCollectionViewItem.HighlightState.forSelection`.
    pub const FOR_SELECTION: NsCollectionViewItemHighlightState =
        NsCollectionViewItemHighlightState(1);

    /// `AppKit.NSCollectionViewItem.HighlightState.forDeselection`.
    pub const FOR_DESELECTION: NsCollectionViewItemHighlightState =
        NsCollectionViewItemHighlightState(2);

    /// `AppKit.NSCollectionViewItem.HighlightState.asDropTarget`.
    pub const AS_DROP_TARGET: NsCollectionViewItemHighlightState =
        NsCollectionViewItemHighlightState(3);
}

/// `AppKit.NSCollectionViewLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionViewLayout", main_actor)
)]
pub struct NsCollectionViewLayout {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionViewLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionViewLayout {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionViewLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionViewLayout> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionViewLayout) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
