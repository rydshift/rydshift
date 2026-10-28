// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSCollectionLayoutSection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionLayoutSection", main_actor)
)]
pub struct NsCollectionLayoutSection {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionLayoutSection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionLayoutSection {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionLayoutSection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionLayoutSection> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionLayoutSection) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionLayoutSection {
    /// `AppKit.NSCollectionLayoutSection.init(group:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(group:)"))]
    pub fn with_group(
        main: MainThread,
        group: &NsCollectionLayoutGroup,
    ) -> NsCollectionLayoutSection {
        let _ = group;
        main.never()
    }

    /// `AppKit.NSCollectionLayoutSection.contentInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInsets"))]
    pub fn content_insets(&self) -> NsDirectionalEdgeInsets {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionLayoutSection.contentInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInsets", set))]
    pub fn set_content_insets(&self, value: NsDirectionalEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutSection.interGroupSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interGroupSpacing"))]
    pub fn inter_group_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionLayoutSection.interGroupSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interGroupSpacing", set))]
    pub fn set_inter_group_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutSection.orthogonalScrollingBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "orthogonalScrollingBehavior")
    )]
    pub fn orthogonal_scrolling_behavior(
        &self,
    ) -> NsCollectionLayoutSectionOrthogonalScrollingBehavior {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionLayoutSection.orthogonalScrollingBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "orthogonalScrollingBehavior", set)
    )]
    pub fn set_orthogonal_scrolling_behavior(
        &self,
        value: NsCollectionLayoutSectionOrthogonalScrollingBehavior,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutSection.boundarySupplementaryItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "boundarySupplementaryItems")
    )]
    pub fn boundary_supplementary_items(&self) -> Vec<NsCollectionLayoutBoundarySupplementaryItem> {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionLayoutSection.boundarySupplementaryItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "boundarySupplementaryItems", set)
    )]
    pub fn set_boundary_supplementary_items(
        &self,
        value: &[&NsCollectionLayoutBoundarySupplementaryItem],
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutSection.supplementariesFollowContentInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "supplementariesFollowContentInsets")
    )]
    pub fn supplementaries_follow_content_insets(&self) -> bool {
        match self.absent {}
    }
}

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
    rydshift_tool::apple(raw = "AppKit.NSCollectionLayoutSectionOrthogonalScrollingBehavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCollectionLayoutSectionOrthogonalScrollingBehavior(pub isize);

impl NsCollectionLayoutSectionOrthogonalScrollingBehavior {
    /// `AppKit.NSCollectionLayoutSectionOrthogonalScrollingBehavior.none`.
    pub const NONE: NsCollectionLayoutSectionOrthogonalScrollingBehavior =
        NsCollectionLayoutSectionOrthogonalScrollingBehavior(0);

    /// `AppKit.NSCollectionLayoutSectionOrthogonalScrollingBehavior.continuous`.
    pub const CONTINUOUS: NsCollectionLayoutSectionOrthogonalScrollingBehavior =
        NsCollectionLayoutSectionOrthogonalScrollingBehavior(1);

    /// `AppKit.NSCollectionLayoutSectionOrthogonalScrollingBehavior.continuousGroupLeadingBoundary`.
    pub const CONTINUOUS_GROUP_LEADING_BOUNDARY:
        NsCollectionLayoutSectionOrthogonalScrollingBehavior =
        NsCollectionLayoutSectionOrthogonalScrollingBehavior(2);

    /// `AppKit.NSCollectionLayoutSectionOrthogonalScrollingBehavior.paging`.
    pub const PAGING: NsCollectionLayoutSectionOrthogonalScrollingBehavior =
        NsCollectionLayoutSectionOrthogonalScrollingBehavior(3);

    /// `AppKit.NSCollectionLayoutSectionOrthogonalScrollingBehavior.groupPaging`.
    pub const GROUP_PAGING: NsCollectionLayoutSectionOrthogonalScrollingBehavior =
        NsCollectionLayoutSectionOrthogonalScrollingBehavior(4);

    /// `AppKit.NSCollectionLayoutSectionOrthogonalScrollingBehavior.groupPagingCentered`.
    pub const GROUP_PAGING_CENTERED: NsCollectionLayoutSectionOrthogonalScrollingBehavior =
        NsCollectionLayoutSectionOrthogonalScrollingBehavior(5);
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
