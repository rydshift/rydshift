// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UICollectionView.ElementCategory`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UICollectionView.ElementCategory")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiCollectionViewElementCategory(pub usize);

impl UiCollectionViewElementCategory {
    /// `UIKit.UICollectionView.ElementCategory.cell`.
    pub const CELL: UiCollectionViewElementCategory = UiCollectionViewElementCategory(0);

    /// `UIKit.UICollectionView.ElementCategory.supplementaryView`.
    pub const SUPPLEMENTARY_VIEW: UiCollectionViewElementCategory =
        UiCollectionViewElementCategory(1);

    /// `UIKit.UICollectionView.ElementCategory.decorationView`.
    pub const DECORATION_VIEW: UiCollectionViewElementCategory = UiCollectionViewElementCategory(2);
}

/// `UIKit.UICollectionViewFlowLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICollectionViewFlowLayout", main_actor)
)]
pub struct UiCollectionViewFlowLayout {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewFlowLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewFlowLayout {
    /// The value as a `UIKit.UICollectionViewLayout`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_collection_view_layout(&self) -> UiCollectionViewLayout {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionViewFlowLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewFlowLayout> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewFlowLayout) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCollectionViewFlowLayout {
    /// `UIKit.UICollectionViewFlowLayout.minimumLineSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumLineSpacing"))]
    pub fn minimum_line_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewFlowLayout.minimumLineSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumLineSpacing", set))]
    pub fn set_minimum_line_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewFlowLayout.minimumInteritemSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumInteritemSpacing"))]
    pub fn minimum_interitem_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewFlowLayout.minimumInteritemSpacing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumInteritemSpacing", set)
    )]
    pub fn set_minimum_interitem_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewFlowLayout.itemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemSize"))]
    pub fn item_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewFlowLayout.itemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemSize", set))]
    pub fn set_item_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewFlowLayout.estimatedItemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "estimatedItemSize"))]
    pub fn estimated_item_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewFlowLayout.estimatedItemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "estimatedItemSize", set))]
    pub fn set_estimated_item_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewFlowLayout.scrollDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollDirection"))]
    pub fn scroll_direction(&self) -> UiCollectionViewScrollDirection {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewFlowLayout.scrollDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollDirection", set))]
    pub fn set_scroll_direction(&self, value: UiCollectionViewScrollDirection) {
        let _ = value;
        match self.absent {}
    }
}

impl UiCollectionViewFlowLayout {
    /// `UIKit.UICollectionViewFlowLayout.headerReferenceSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerReferenceSize"))]
    pub fn header_reference_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewFlowLayout.headerReferenceSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerReferenceSize", set))]
    pub fn set_header_reference_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewFlowLayout.footerReferenceSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "footerReferenceSize"))]
    pub fn footer_reference_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewFlowLayout.footerReferenceSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "footerReferenceSize", set))]
    pub fn set_footer_reference_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewFlowLayout.sectionInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sectionInset"))]
    pub fn section_inset(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewFlowLayout.sectionInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sectionInset", set))]
    pub fn set_section_inset(&self, value: UiEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewFlowLayout.sectionInsetReference`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sectionInsetReference"))]
    pub fn section_inset_reference(&self) -> UiCollectionViewFlowLayoutSectionInsetReference {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewFlowLayout.sectionInsetReference`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sectionInsetReference", set)
    )]
    pub fn set_section_inset_reference(
        &self,
        value: UiCollectionViewFlowLayoutSectionInsetReference,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewFlowLayout.sectionHeadersPinToVisibleBounds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sectionHeadersPinToVisibleBounds")
    )]
    pub fn section_headers_pin_to_visible_bounds(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewFlowLayout.sectionHeadersPinToVisibleBounds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sectionHeadersPinToVisibleBounds", set)
    )]
    pub fn set_section_headers_pin_to_visible_bounds(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
