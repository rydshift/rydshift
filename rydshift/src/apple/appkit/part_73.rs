// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsCollectionLayoutEdgeSpacing {
    /// `AppKit.NSCollectionLayoutEdgeSpacing.init(leading:top:trailing:bottom:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(leading:top:trailing:bottom:)")
    )]
    pub fn with_leading_top_trailing_bottom(
        main: MainThread,
        leading: Option<&NsCollectionLayoutSpacing>,
        top: Option<&NsCollectionLayoutSpacing>,
        trailing: Option<&NsCollectionLayoutSpacing>,
        bottom: Option<&NsCollectionLayoutSpacing>,
    ) -> NsCollectionLayoutEdgeSpacing {
        let _ = (leading, top, trailing, bottom);
        main.never()
    }

    /// `AppKit.NSCollectionLayoutEdgeSpacing.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leading"))]
    pub fn leading(&self) -> Option<NsCollectionLayoutSpacing> {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutEdgeSpacing.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "top"))]
    pub fn top(&self) -> Option<NsCollectionLayoutSpacing> {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutEdgeSpacing.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailing"))]
    pub fn trailing(&self) -> Option<NsCollectionLayoutSpacing> {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutEdgeSpacing.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottom"))]
    pub fn bottom(&self) -> Option<NsCollectionLayoutSpacing> {
        match self.absent {}
    }
}

/// `AppKit.NSCollectionLayoutGroup`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionLayoutGroup", main_actor)
)]
pub struct NsCollectionLayoutGroup {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionLayoutGroup {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionLayoutGroup {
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

    /// The value, where `object` is a `AppKit.NSCollectionLayoutGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionLayoutGroup> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionLayoutGroup) -> bool {
        let _ = other;
        match self.absent {}
    }
}
