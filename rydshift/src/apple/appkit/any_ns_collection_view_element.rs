// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSCollectionViewElement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSCollectionViewElement")
)]
pub struct AnyNsCollectionViewElement {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsCollectionViewElement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsCollectionViewElement {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsCollectionViewElement) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSCollectionViewFlowLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionViewFlowLayout", main_actor)
)]
pub struct NsCollectionViewFlowLayout {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionViewFlowLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionViewFlowLayout {
    /// The value as a `AppKit.NSCollectionViewLayout`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_collection_view_layout(&self) -> NsCollectionViewLayout {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionViewFlowLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionViewFlowLayout> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionViewFlowLayout) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionViewFlowLayout {
    /// `AppKit.NSCollectionViewFlowLayout.minimumLineSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumLineSpacing"))]
    pub fn minimum_line_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayout.minimumLineSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumLineSpacing", set))]
    pub fn set_minimum_line_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.minimumInteritemSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumInteritemSpacing"))]
    pub fn minimum_interitem_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayout.minimumInteritemSpacing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumInteritemSpacing", set)
    )]
    pub fn set_minimum_interitem_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.itemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemSize"))]
    pub fn item_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayout.itemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemSize", set))]
    pub fn set_item_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.estimatedItemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "estimatedItemSize"))]
    pub fn estimated_item_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayout.estimatedItemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "estimatedItemSize", set))]
    pub fn set_estimated_item_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.scrollDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollDirection"))]
    pub fn scroll_direction(&self) -> NsCollectionViewScrollDirection {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayout.scrollDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollDirection", set))]
    pub fn set_scroll_direction(&self, value: NsCollectionViewScrollDirection) {
        let _ = value;
        match self.absent {}
    }
}

impl NsCollectionViewFlowLayout {
    /// `AppKit.NSCollectionViewFlowLayout.headerReferenceSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerReferenceSize"))]
    pub fn header_reference_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayout.headerReferenceSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerReferenceSize", set))]
    pub fn set_header_reference_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.footerReferenceSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "footerReferenceSize"))]
    pub fn footer_reference_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayout.footerReferenceSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "footerReferenceSize", set))]
    pub fn set_footer_reference_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.sectionInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sectionInset"))]
    pub fn section_inset(&self) -> NsEdgeInsets {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayout.sectionInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sectionInset", set))]
    pub fn set_section_inset(&self, value: NsEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.sectionHeadersPinToVisibleBounds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sectionHeadersPinToVisibleBounds")
    )]
    pub fn section_headers_pin_to_visible_bounds(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayout.sectionHeadersPinToVisibleBounds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sectionHeadersPinToVisibleBounds", set)
    )]
    pub fn set_section_headers_pin_to_visible_bounds(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.sectionFootersPinToVisibleBounds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sectionFootersPinToVisibleBounds")
    )]
    pub fn section_footers_pin_to_visible_bounds(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayout.sectionFootersPinToVisibleBounds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sectionFootersPinToVisibleBounds", set)
    )]
    pub fn set_section_footers_pin_to_visible_bounds(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
