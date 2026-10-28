// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCollectionLayoutAnchor {
    /// `AppKit.NSCollectionLayoutAnchor.init(edges:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(edges:)"))]
    pub fn with_edges(main: MainThread, edges: &NsDirectionalRectEdge) -> NsCollectionLayoutAnchor {
        let _ = edges;
        main.never()
    }

    /// `AppKit.NSCollectionLayoutAnchor.init(edges:absoluteOffset:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(edges:absoluteOffset:)"))]
    pub fn with_edges_absolute_offset(
        main: MainThread,
        edges: &NsDirectionalRectEdge,
        absolute_offset: CgPoint,
    ) -> NsCollectionLayoutAnchor {
        let _ = (edges, absolute_offset);
        main.never()
    }

    /// `AppKit.NSCollectionLayoutAnchor.init(edges:fractionalOffset:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(edges:fractionalOffset:)"))]
    pub fn with_edges_fractional_offset(
        main: MainThread,
        edges: &NsDirectionalRectEdge,
        fractional_offset: CgPoint,
    ) -> NsCollectionLayoutAnchor {
        let _ = (edges, fractional_offset);
        main.never()
    }

    /// `AppKit.NSCollectionLayoutAnchor.edges`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "edges"))]
    pub fn edges(&self) -> NsDirectionalRectEdge {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutAnchor.offset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "offset"))]
    pub fn offset(&self) -> CgPoint {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutAnchor.isAbsoluteOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAbsoluteOffset"))]
    pub fn is_absolute_offset(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutAnchor.isFractionalOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFractionalOffset"))]
    pub fn is_fractional_offset(&self) -> bool {
        match self.absent {}
    }
}

/// `AppKit.NSCollectionLayoutBoundarySupplementaryItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "AppKit.NSCollectionLayoutBoundarySupplementaryItem",
        main_actor
    )
)]
pub struct NsCollectionLayoutBoundarySupplementaryItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionLayoutBoundarySupplementaryItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionLayoutBoundarySupplementaryItem {
    /// The value as a `AppKit.NSCollectionLayoutSupplementaryItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_collection_layout_supplementary_item(
        &self,
    ) -> NsCollectionLayoutSupplementaryItem {
        match self.absent {}
    }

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

    /// The value, where `object` is a `AppKit.NSCollectionLayoutBoundarySupplementaryItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionLayoutBoundarySupplementaryItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionLayoutBoundarySupplementaryItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
