// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `AppKit.NSCollectionLayoutDimension`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionLayoutDimension", main_actor)
)]
pub struct NsCollectionLayoutDimension {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionLayoutDimension {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionLayoutDimension {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionLayoutDimension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionLayoutDimension> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionLayoutDimension) -> bool {
        let _ = other;
        match self.absent {}
    }
}
