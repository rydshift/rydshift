// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.NSCollectionLayoutDimension`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSCollectionLayoutDimension", main_actor)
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

    /// The value, where `object` is a `UIKit.NSCollectionLayoutDimension`.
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
    /// `UIKit.NSCollectionLayoutDimension.fractionalWidth(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "fractionalWidth(_:)"))]
    pub fn fractional_width(
        main: MainThread,
        fractional_width: f64,
    ) -> NsCollectionLayoutDimension {
        let _ = fractional_width;
        main.never()
    }

    /// `UIKit.NSCollectionLayoutDimension.fractionalHeight(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "fractionalHeight(_:)"))]
    pub fn fractional_height(
        main: MainThread,
        fractional_height: f64,
    ) -> NsCollectionLayoutDimension {
        let _ = fractional_height;
        main.never()
    }

    /// `UIKit.NSCollectionLayoutDimension.absolute(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "absolute(_:)"))]
    pub fn absolute(main: MainThread, absolute_dimension: f64) -> NsCollectionLayoutDimension {
        let _ = absolute_dimension;
        main.never()
    }

    /// `UIKit.NSCollectionLayoutDimension.estimated(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "estimated(_:)"))]
    pub fn estimated(main: MainThread, estimated_dimension: f64) -> NsCollectionLayoutDimension {
        let _ = estimated_dimension;
        main.never()
    }

    /// `UIKit.NSCollectionLayoutDimension.uniformAcrossSiblings(estimate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "uniformAcrossSiblings(estimate:)")
    )]
    pub fn uniform_across_siblings(
        main: MainThread,
        estimated_dimension: f64,
    ) -> NsCollectionLayoutDimension {
        let _ = estimated_dimension;
        main.never()
    }

    /// `UIKit.NSCollectionLayoutDimension.isFractionalWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFractionalWidth"))]
    pub fn is_fractional_width(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutDimension.isFractionalHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFractionalHeight"))]
    pub fn is_fractional_height(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutDimension.isAbsolute`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAbsolute"))]
    pub fn is_absolute(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutDimension.isEstimated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEstimated"))]
    pub fn is_estimated(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutDimension.isUniformAcrossSiblings`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isUniformAcrossSiblings"))]
    pub fn is_uniform_across_siblings(&self) -> bool {
        match self.absent {}
    }
}

impl NsCollectionLayoutDimension {
    /// `UIKit.NSCollectionLayoutDimension.dimension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dimension"))]
    pub fn dimension(&self) -> f64 {
        match self.absent {}
    }
}

/// `UIKit.NSCollectionLayoutEdgeSpacing`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSCollectionLayoutEdgeSpacing", main_actor)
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

    /// The value, where `object` is a `UIKit.NSCollectionLayoutEdgeSpacing`.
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
    /// `UIKit.NSCollectionLayoutEdgeSpacing.init(leading:top:trailing:bottom:)`.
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

    /// `UIKit.NSCollectionLayoutEdgeSpacing.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leading"))]
    pub fn leading(&self) -> Option<NsCollectionLayoutSpacing> {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutEdgeSpacing.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "top"))]
    pub fn top(&self) -> Option<NsCollectionLayoutSpacing> {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutEdgeSpacing.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailing"))]
    pub fn trailing(&self) -> Option<NsCollectionLayoutSpacing> {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutEdgeSpacing.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottom"))]
    pub fn bottom(&self) -> Option<NsCollectionLayoutSpacing> {
        match self.absent {}
    }
}
