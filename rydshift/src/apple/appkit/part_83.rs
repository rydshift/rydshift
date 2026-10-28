// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCollectionViewGridLayout {
    /// `AppKit.NSCollectionViewGridLayout.margins`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "margins"))]
    pub fn margins(&self) -> NsEdgeInsets {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewGridLayout.margins`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "margins", set))]
    pub fn set_margins(&self, value: NsEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewGridLayout.minimumInteritemSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumInteritemSpacing"))]
    pub fn minimum_interitem_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewGridLayout.minimumInteritemSpacing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumInteritemSpacing", set)
    )]
    pub fn set_minimum_interitem_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewGridLayout.minimumLineSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumLineSpacing"))]
    pub fn minimum_line_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewGridLayout.minimumLineSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumLineSpacing", set))]
    pub fn set_minimum_line_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewGridLayout.maximumNumberOfRows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumNumberOfRows"))]
    pub fn maximum_number_of_rows(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewGridLayout.maximumNumberOfRows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumNumberOfRows", set))]
    pub fn set_maximum_number_of_rows(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewGridLayout.maximumNumberOfColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumNumberOfColumns"))]
    pub fn maximum_number_of_columns(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewGridLayout.maximumNumberOfColumns`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumNumberOfColumns", set)
    )]
    pub fn set_maximum_number_of_columns(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }
}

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
