// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSCollectionLayoutItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionLayoutItem", main_actor)
)]
pub struct NsCollectionLayoutItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionLayoutItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionLayoutItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionLayoutItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionLayoutItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionLayoutItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionLayoutItem {
    /// `AppKit.NSCollectionLayoutItem.init(layoutSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(layoutSize:)"))]
    pub fn with_layout_size(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
    ) -> NsCollectionLayoutItem {
        let _ = layout_size;
        main.never()
    }

    /// `AppKit.NSCollectionLayoutItem.init(layoutSize:supplementaryItems:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(layoutSize:supplementaryItems:)")
    )]
    pub fn with_layout_size_supplementary_items(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
        supplementary_items: &[&NsCollectionLayoutSupplementaryItem],
    ) -> NsCollectionLayoutItem {
        let _ = (layout_size, supplementary_items);
        main.never()
    }

    /// `AppKit.NSCollectionLayoutItem.contentInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInsets"))]
    pub fn content_insets(&self) -> NsDirectionalEdgeInsets {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionLayoutItem.contentInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInsets", set))]
    pub fn set_content_insets(&self, value: &NsDirectionalEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutItem.edgeSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "edgeSpacing"))]
    pub fn edge_spacing(&self) -> Option<NsCollectionLayoutEdgeSpacing> {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionLayoutItem.edgeSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "edgeSpacing", set))]
    pub fn set_edge_spacing(&self, value: Option<&NsCollectionLayoutEdgeSpacing>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutItem.layoutSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutSize"))]
    pub fn layout_size(&self) -> NsCollectionLayoutSize {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutItem.supplementaryItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supplementaryItems"))]
    pub fn supplementary_items(&self) -> Vec<NsCollectionLayoutSupplementaryItem> {
        match self.absent {}
    }
}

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
    pub fn set_content_insets(&self, value: &NsDirectionalEdgeInsets) {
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
