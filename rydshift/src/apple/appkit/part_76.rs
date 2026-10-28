// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCollectionLayoutSection {
    /// Sets `AppKit.NSCollectionLayoutSection.supplementariesFollowContentInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "supplementariesFollowContentInsets", set)
    )]
    pub fn set_supplementaries_follow_content_insets(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutSection.decorationItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "decorationItems"))]
    pub fn decoration_items(&self) -> Vec<NsCollectionLayoutDecorationItem> {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionLayoutSection.decorationItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "decorationItems", set))]
    pub fn set_decoration_items(&self, value: &[&NsCollectionLayoutDecorationItem]) {
        let _ = value;
        match self.absent {}
    }
}

/// `AppKit.NSCollectionLayoutSectionOrthogonalScrollingBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSCollectionLayoutSectionOrthogonalScrollingBehavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsCollectionLayoutSectionOrthogonalScrollingBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "continuous"))]
    Continuous,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "continuousGroupLeadingBoundary")
    )]
    ContinuousGroupLeadingBoundary,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "paging"))]
    Paging,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "groupPaging"))]
    GroupPaging,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "groupPagingCentered"))]
    GroupPagingCentered,
}

/// `AppKit.NSCollectionLayoutSize`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionLayoutSize", main_actor)
)]
pub struct NsCollectionLayoutSize {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionLayoutSize {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionLayoutSize {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionLayoutSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionLayoutSize> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionLayoutSize) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionLayoutSize {
    /// `AppKit.NSCollectionLayoutSize.init(widthDimension:heightDimension:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(widthDimension:heightDimension:)")
    )]
    pub fn with_width_dimension_height_dimension(
        main: MainThread,
        width: &NsCollectionLayoutDimension,
        height: &NsCollectionLayoutDimension,
    ) -> NsCollectionLayoutSize {
        let _ = (width, height);
        main.never()
    }

    /// `AppKit.NSCollectionLayoutSize.widthDimension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "widthDimension"))]
    pub fn width_dimension(&self) -> NsCollectionLayoutDimension {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutSize.heightDimension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "heightDimension"))]
    pub fn height_dimension(&self) -> NsCollectionLayoutDimension {
        match self.absent {}
    }
}

/// `AppKit.NSCollectionLayoutSpacing`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionLayoutSpacing", main_actor)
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

    /// The value, where `object` is a `AppKit.NSCollectionLayoutSpacing`.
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
    /// `AppKit.NSCollectionLayoutSpacing.flexible(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "flexible(_:)"))]
    pub fn flexible(main: MainThread, flexible_spacing: f64) -> NsCollectionLayoutSpacing {
        let _ = flexible_spacing;
        main.never()
    }

    /// `AppKit.NSCollectionLayoutSpacing.fixed(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "fixed(_:)"))]
    pub fn fixed(main: MainThread, fixed_spacing: f64) -> NsCollectionLayoutSpacing {
        let _ = fixed_spacing;
        main.never()
    }

    /// `AppKit.NSCollectionLayoutSpacing.spacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "spacing"))]
    pub fn spacing(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutSpacing.isFlexible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFlexible"))]
    pub fn is_flexible(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutSpacing.isFixed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFixed"))]
    pub fn is_fixed(&self) -> bool {
        match self.absent {}
    }
}
