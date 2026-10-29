// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCollectionViewGridLayout {
    /// `AppKit.NSCollectionViewGridLayout.minimumItemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumItemSize"))]
    pub fn minimum_item_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewGridLayout.minimumItemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumItemSize", set))]
    pub fn set_minimum_item_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewGridLayout.maximumItemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumItemSize"))]
    pub fn maximum_item_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewGridLayout.maximumItemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumItemSize", set))]
    pub fn set_maximum_item_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewGridLayout.backgroundColors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColors"))]
    pub fn background_colors(&self) -> Option<Vec<NsColor>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewGridLayout.backgroundColors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColors", set))]
    pub fn set_background_colors(&self, value: Option<&[&NsColor]>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewGridLayout.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsCollectionViewGridLayout> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSCollectionViewGridLayout.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCollectionViewGridLayout {
        main.never()
    }
}

/// `AppKit.NSCollectionViewItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionViewItem", main_actor)
)]
pub struct NsCollectionViewItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionViewItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionViewItem {
    /// The value as a `AppKit.NSViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view_controller(&self) -> NsViewController {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionViewItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionViewItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionViewItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
