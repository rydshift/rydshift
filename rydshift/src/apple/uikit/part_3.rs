// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAttributedStringTextLayoutSectionKey {
    /// `UIKit.NSAttributedString.TextLayoutSectionKey.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", module = "UIKit")
    )]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAttributedStringTextLayoutSectionKey {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.NSAttributedString.TextLayoutSectionKey.orientation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "orientation", module = "UIKit")
    )]
    pub fn orientation(platform: Platform) -> NsAttributedStringTextLayoutSectionKey {
        platform.never()
    }

    /// `UIKit.NSAttributedString.TextLayoutSectionKey.range`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "range", module = "UIKit")
    )]
    pub fn range(platform: Platform) -> NsAttributedStringTextLayoutSectionKey {
        platform.never()
    }
}

/// `UIKit.NSCollectionLayoutAnchor`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSCollectionLayoutAnchor", main_actor)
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

    /// The value, where `object` is a `UIKit.NSCollectionLayoutAnchor`.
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
    /// `UIKit.NSCollectionLayoutAnchor.init(edges:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(edges:)"))]
    pub fn with_edges(main: MainThread, edges: NsDirectionalRectEdge) -> NsCollectionLayoutAnchor {
        let _ = edges;
        main.never()
    }

    /// `UIKit.NSCollectionLayoutAnchor.init(edges:absoluteOffset:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(edges:absoluteOffset:)"))]
    pub fn with_edges_absolute_offset(
        main: MainThread,
        edges: NsDirectionalRectEdge,
        absolute_offset: CgPoint,
    ) -> NsCollectionLayoutAnchor {
        let _ = (edges, absolute_offset);
        main.never()
    }

    /// `UIKit.NSCollectionLayoutAnchor.init(edges:fractionalOffset:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(edges:fractionalOffset:)"))]
    pub fn with_edges_fractional_offset(
        main: MainThread,
        edges: NsDirectionalRectEdge,
        fractional_offset: CgPoint,
    ) -> NsCollectionLayoutAnchor {
        let _ = (edges, fractional_offset);
        main.never()
    }

    /// `UIKit.NSCollectionLayoutAnchor.edges`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "edges"))]
    pub fn edges(&self) -> NsDirectionalRectEdge {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutAnchor.offset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "offset"))]
    pub fn offset(&self) -> CgPoint {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutAnchor.isAbsoluteOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAbsoluteOffset"))]
    pub fn is_absolute_offset(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutAnchor.isFractionalOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFractionalOffset"))]
    pub fn is_fractional_offset(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutAnchor.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCollectionLayoutAnchor {
        main.never()
    }
}

/// `UIKit.NSCollectionLayoutBoundarySupplementaryItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "UIKit.NSCollectionLayoutBoundarySupplementaryItem",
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
    /// The value as a `UIKit.NSCollectionLayoutSupplementaryItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_collection_layout_supplementary_item(
        &self,
    ) -> NsCollectionLayoutSupplementaryItem {
        match self.absent {}
    }

    /// The value as a `UIKit.NSCollectionLayoutItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_collection_layout_item(&self) -> NsCollectionLayoutItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSCollectionLayoutBoundarySupplementaryItem`.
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
