// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCollectionLayoutBoundarySupplementaryItem {
    /// `AppKit.NSCollectionLayoutBoundarySupplementaryItem.init(layoutSize:elementKind:alignment:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(layoutSize:elementKind:alignment:)")
    )]
    pub fn with_layout_size_element_kind_alignment(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
        element_kind: &str,
        alignment: NsRectAlignment,
    ) -> NsCollectionLayoutBoundarySupplementaryItem {
        let _ = (layout_size, element_kind, alignment);
        main.never()
    }

    /// `AppKit.NSCollectionLayoutBoundarySupplementaryItem.init(layoutSize:elementKind:alignment:absoluteOffset:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(layoutSize:elementKind:alignment:absoluteOffset:)")
    )]
    pub fn with_layout_size_element_kind_alignment_absolute_offset(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
        element_kind: &str,
        alignment: NsRectAlignment,
        absolute_offset: CgPoint,
    ) -> NsCollectionLayoutBoundarySupplementaryItem {
        let _ = (layout_size, element_kind, alignment, absolute_offset);
        main.never()
    }

    /// `AppKit.NSCollectionLayoutBoundarySupplementaryItem.extendsBoundary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "extendsBoundary"))]
    pub fn extends_boundary(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionLayoutBoundarySupplementaryItem.extendsBoundary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "extendsBoundary", set))]
    pub fn set_extends_boundary(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutBoundarySupplementaryItem.pinToVisibleBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pinToVisibleBounds"))]
    pub fn pin_to_visible_bounds(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionLayoutBoundarySupplementaryItem.pinToVisibleBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pinToVisibleBounds", set))]
    pub fn set_pin_to_visible_bounds(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutBoundarySupplementaryItem.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> NsRectAlignment {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutBoundarySupplementaryItem.offset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "offset"))]
    pub fn offset(&self) -> CgPoint {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutBoundarySupplementaryItem.init(layoutSize:elementKind:containerAnchor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(layoutSize:elementKind:containerAnchor:)")
    )]
    pub fn with_layout_size_element_kind_container_anchor(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
        element_kind: &str,
        container_anchor: &NsCollectionLayoutAnchor,
    ) -> NsCollectionLayoutBoundarySupplementaryItem {
        let _ = (layout_size, element_kind, container_anchor);
        main.never()
    }

    /// `AppKit.NSCollectionLayoutBoundarySupplementaryItem.init(layoutSize:elementKind:containerAnchor:itemAnchor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(layoutSize:elementKind:containerAnchor:itemAnchor:)")
    )]
    pub fn with_layout_size_element_kind_container_anchor_item_anchor(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
        element_kind: &str,
        container_anchor: &NsCollectionLayoutAnchor,
        item_anchor: &NsCollectionLayoutAnchor,
    ) -> NsCollectionLayoutBoundarySupplementaryItem {
        let _ = (layout_size, element_kind, container_anchor, item_anchor);
        main.never()
    }
}

impl NsCollectionLayoutBoundarySupplementaryItem {
    /// `AppKit.NSCollectionLayoutBoundarySupplementaryItem.init(layoutSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(layoutSize:)"))]
    pub fn with_layout_size(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
    ) -> NsCollectionLayoutBoundarySupplementaryItem {
        let _ = layout_size;
        main.never()
    }

    /// `AppKit.NSCollectionLayoutBoundarySupplementaryItem.init(layoutSize:supplementaryItems:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(layoutSize:supplementaryItems:)")
    )]
    pub fn with_layout_size_supplementary_items(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
        supplementary_items: &[&NsCollectionLayoutSupplementaryItem],
    ) -> NsCollectionLayoutBoundarySupplementaryItem {
        let _ = (layout_size, supplementary_items);
        main.never()
    }
}

/// `AppKit.NSCollectionLayoutDecorationItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionLayoutDecorationItem", main_actor)
)]
pub struct NsCollectionLayoutDecorationItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionLayoutDecorationItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionLayoutDecorationItem {
    /// The value as a `AppKit.NSCollectionLayoutItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_collection_layout_item(&self) -> NsCollectionLayoutItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionLayoutDecorationItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionLayoutDecorationItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionLayoutDecorationItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionLayoutDecorationItem {
    /// `AppKit.NSCollectionLayoutDecorationItem.background(elementKind:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "background(elementKind:)")
    )]
    pub fn background(main: MainThread, element_kind: &str) -> NsCollectionLayoutDecorationItem {
        let _ = element_kind;
        main.never()
    }

    /// `AppKit.NSCollectionLayoutDecorationItem.zIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zIndex"))]
    pub fn z_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionLayoutDecorationItem.zIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zIndex", set))]
    pub fn set_z_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutDecorationItem.elementKind`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "elementKind"))]
    pub fn element_kind(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutDecorationItem.init(layoutSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(layoutSize:)"))]
    pub fn with_layout_size(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
    ) -> NsCollectionLayoutDecorationItem {
        let _ = layout_size;
        main.never()
    }

    /// `AppKit.NSCollectionLayoutDecorationItem.init(layoutSize:supplementaryItems:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(layoutSize:supplementaryItems:)")
    )]
    pub fn with_layout_size_supplementary_items(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
        supplementary_items: &[&NsCollectionLayoutSupplementaryItem],
    ) -> NsCollectionLayoutDecorationItem {
        let _ = (layout_size, supplementary_items);
        main.never()
    }
}
