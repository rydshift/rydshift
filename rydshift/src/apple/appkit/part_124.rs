// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCollectionViewItem {
    /// `AppKit.NSCollectionViewItem.collectionView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collectionView"))]
    pub fn collection_view(&self) -> Option<NsCollectionView> {
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewItem.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected"))]
    pub fn is_selected(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewItem.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected", set))]
    pub fn set_is_selected(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewItem.highlightState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "highlightState"))]
    pub fn highlight_state(&self) -> NsCollectionViewItemHighlightState {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewItem.highlightState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "highlightState", set))]
    pub fn set_highlight_state(&self, value: NsCollectionViewItemHighlightState) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewItem.imageView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageView"))]
    pub fn image_view(&self) -> Option<NsImageView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewItem.imageView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageView", set))]
    pub fn set_image_view(&self, value: Option<&NsImageView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewItem.textField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textField"))]
    pub fn text_field(&self) -> Option<NsTextField> {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewItem.textField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textField", set))]
    pub fn set_text_field(&self, value: Option<&NsTextField>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewItem.draggingImageComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggingImageComponents"))]
    pub fn dragging_image_components(&self) -> Vec<NsDraggingImageComponent> {
        match self.absent {}
    }
}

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
