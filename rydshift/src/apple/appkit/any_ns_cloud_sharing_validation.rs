// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSCloudSharingValidation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSCloudSharingValidation")
)]
pub struct AnyNsCloudSharingValidation {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsCloudSharingValidation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsCloudSharingValidation {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsCloudSharingValidation) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSCollectionElementCategory`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSCollectionElementCategory")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCollectionElementCategory(pub isize);

impl NsCollectionElementCategory {
    /// `AppKit.NSCollectionElementCategory.item`.
    pub const ITEM: NsCollectionElementCategory = NsCollectionElementCategory(0);

    /// `AppKit.NSCollectionElementCategory.supplementaryView`.
    pub const SUPPLEMENTARY_VIEW: NsCollectionElementCategory = NsCollectionElementCategory(1);

    /// `AppKit.NSCollectionElementCategory.decorationView`.
    pub const DECORATION_VIEW: NsCollectionElementCategory = NsCollectionElementCategory(2);

    /// `AppKit.NSCollectionElementCategory.interItemGap`.
    pub const INTER_ITEM_GAP: NsCollectionElementCategory = NsCollectionElementCategory(3);
}

/// `AppKit.NSCollectionLayoutAnchor`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionLayoutAnchor", main_actor)
)]
pub struct NsCollectionLayoutAnchor {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionLayoutAnchor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionLayoutAnchor {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionLayoutAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionLayoutAnchor> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionLayoutAnchor) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionLayoutAnchor {
    /// `AppKit.NSCollectionLayoutAnchor.init(edges:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(edges:)"))]
    pub fn with_edges(main: MainThread, edges: NsDirectionalRectEdge) -> NsCollectionLayoutAnchor {
        let _ = edges;
        main.never()
    }

    /// `AppKit.NSCollectionLayoutAnchor.init(edges:absoluteOffset:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(edges:absoluteOffset:)"))]
    pub fn with_edges_absolute_offset(
        main: MainThread,
        edges: NsDirectionalRectEdge,
        absolute_offset: CgPoint,
    ) -> NsCollectionLayoutAnchor {
        let _ = (edges, absolute_offset);
        main.never()
    }

    /// `AppKit.NSCollectionLayoutAnchor.init(edges:fractionalOffset:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(edges:fractionalOffset:)"))]
    pub fn with_edges_fractional_offset(
        main: MainThread,
        edges: NsDirectionalRectEdge,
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
