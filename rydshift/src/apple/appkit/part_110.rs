// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsCollectionLayoutDimension {
    /// `AppKit.NSCollectionLayoutDimension.fractionalWidth(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "fractionalWidth(_:)"))]
    pub fn fractional_width(
        main: MainThread,
        fractional_width: f64,
    ) -> NsCollectionLayoutDimension {
        let _ = fractional_width;
        main.never()
    }

    /// `AppKit.NSCollectionLayoutDimension.fractionalHeight(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "fractionalHeight(_:)"))]
    pub fn fractional_height(
        main: MainThread,
        fractional_height: f64,
    ) -> NsCollectionLayoutDimension {
        let _ = fractional_height;
        main.never()
    }

    /// `AppKit.NSCollectionLayoutDimension.absolute(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "absolute(_:)"))]
    pub fn absolute(main: MainThread, absolute_dimension: f64) -> NsCollectionLayoutDimension {
        let _ = absolute_dimension;
        main.never()
    }

    /// `AppKit.NSCollectionLayoutDimension.estimated(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "estimated(_:)"))]
    pub fn estimated(main: MainThread, estimated_dimension: f64) -> NsCollectionLayoutDimension {
        let _ = estimated_dimension;
        main.never()
    }

    /// `AppKit.NSCollectionLayoutDimension.isFractionalWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFractionalWidth"))]
    pub fn is_fractional_width(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutDimension.isFractionalHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFractionalHeight"))]
    pub fn is_fractional_height(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutDimension.isAbsolute`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAbsolute"))]
    pub fn is_absolute(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutDimension.isEstimated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEstimated"))]
    pub fn is_estimated(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutDimension.dimension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dimension"))]
    pub fn dimension(&self) -> f64 {
        match self.absent {}
    }
}

/// `AppKit.NSCollectionLayoutEdgeSpacing`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionLayoutEdgeSpacing", main_actor)
)]
pub struct NsCollectionLayoutEdgeSpacing {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionLayoutEdgeSpacing {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionLayoutEdgeSpacing {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionLayoutEdgeSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionLayoutEdgeSpacing> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionLayoutEdgeSpacing) -> bool {
        let _ = other;
        match self.absent {}
    }
}
