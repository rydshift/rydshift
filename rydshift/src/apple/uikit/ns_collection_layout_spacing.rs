// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.NSCollectionLayoutSpacing`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSCollectionLayoutSpacing", main_actor)
)]
pub struct NsCollectionLayoutSpacing {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionLayoutSpacing {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionLayoutSpacing {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSCollectionLayoutSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionLayoutSpacing> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionLayoutSpacing) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionLayoutSpacing {
    /// `UIKit.NSCollectionLayoutSpacing.flexible(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "flexible(_:)"))]
    pub fn flexible(main: MainThread, flexible_spacing: f64) -> NsCollectionLayoutSpacing {
        let _ = flexible_spacing;
        main.never()
    }

    /// `UIKit.NSCollectionLayoutSpacing.fixed(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "fixed(_:)"))]
    pub fn fixed(main: MainThread, fixed_spacing: f64) -> NsCollectionLayoutSpacing {
        let _ = fixed_spacing;
        main.never()
    }

    /// `UIKit.NSCollectionLayoutSpacing.spacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "spacing"))]
    pub fn spacing(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutSpacing.isFlexible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFlexible"))]
    pub fn is_flexible(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutSpacing.isFixed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFixed"))]
    pub fn is_fixed(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutSpacing.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCollectionLayoutSpacing {
        main.never()
    }
}

/// `UIKit.NSCollectionLayoutSupplementaryItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSCollectionLayoutSupplementaryItem", main_actor)
)]
pub struct NsCollectionLayoutSupplementaryItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionLayoutSupplementaryItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionLayoutSupplementaryItem {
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

    /// The value, where `object` is a `UIKit.NSCollectionLayoutSupplementaryItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionLayoutSupplementaryItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionLayoutSupplementaryItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionLayoutSupplementaryItem {
    /// `UIKit.NSCollectionLayoutSupplementaryItem.init(layoutSize:elementKind:containerAnchor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(layoutSize:elementKind:containerAnchor:)")
    )]
    pub fn with_layout_size_element_kind_container_anchor(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
        element_kind: &str,
        container_anchor: &NsCollectionLayoutAnchor,
    ) -> NsCollectionLayoutSupplementaryItem {
        let _ = (layout_size, element_kind, container_anchor);
        main.never()
    }

    /// `UIKit.NSCollectionLayoutSupplementaryItem.init(layoutSize:elementKind:containerAnchor:itemAnchor:)`.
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
    ) -> NsCollectionLayoutSupplementaryItem {
        let _ = (layout_size, element_kind, container_anchor, item_anchor);
        main.never()
    }

    /// `UIKit.NSCollectionLayoutSupplementaryItem.zIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zIndex"))]
    pub fn z_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.NSCollectionLayoutSupplementaryItem.zIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zIndex", set))]
    pub fn set_z_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutSupplementaryItem.elementKind`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "elementKind"))]
    pub fn element_kind(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutSupplementaryItem.containerAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "containerAnchor"))]
    pub fn container_anchor(&self) -> NsCollectionLayoutAnchor {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutSupplementaryItem.itemAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemAnchor"))]
    pub fn item_anchor(&self) -> Option<NsCollectionLayoutAnchor> {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutSupplementaryItem.init(layoutSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(layoutSize:)"))]
    pub fn with_layout_size(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
    ) -> NsCollectionLayoutSupplementaryItem {
        let _ = layout_size;
        main.never()
    }

    /// `UIKit.NSCollectionLayoutSupplementaryItem.init(layoutSize:supplementaryItems:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(layoutSize:supplementaryItems:)")
    )]
    pub fn with_layout_size_supplementary_items(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
        supplementary_items: &[&NsCollectionLayoutSupplementaryItem],
    ) -> NsCollectionLayoutSupplementaryItem {
        let _ = (layout_size, supplementary_items);
        main.never()
    }

    /// `UIKit.NSCollectionLayoutSupplementaryItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCollectionLayoutSupplementaryItem {
        main.never()
    }
}
