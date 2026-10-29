// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCollectionLayoutSection {
    /// `UIKit.NSCollectionLayoutSection.list(using:layoutEnvironment:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "list(using:layoutEnvironment:)")
    )]
    pub fn list(
        main: MainThread,
        configuration: &UiCollectionLayoutListConfiguration,
        layout_environment: &AnyNsCollectionLayoutEnvironment,
    ) -> NsCollectionLayoutSection {
        let _ = (configuration, layout_environment);
        main.never()
    }

    /// `UIKit.NSCollectionLayoutSection.init(group:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(group:)"))]
    pub fn with_group(
        main: MainThread,
        group: &NsCollectionLayoutGroup,
    ) -> NsCollectionLayoutSection {
        let _ = group;
        main.never()
    }

    /// `UIKit.NSCollectionLayoutSection.contentInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInsets"))]
    pub fn content_insets(&self) -> NsDirectionalEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.NSCollectionLayoutSection.contentInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInsets", set))]
    pub fn set_content_insets(&self, value: NsDirectionalEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutSection.interGroupSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interGroupSpacing"))]
    pub fn inter_group_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSCollectionLayoutSection.interGroupSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interGroupSpacing", set))]
    pub fn set_inter_group_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutSection.contentInsetsReference`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInsetsReference"))]
    pub fn content_insets_reference(&self) -> UiContentInsetsReference {
        match self.absent {}
    }

    /// Sets `UIKit.NSCollectionLayoutSection.contentInsetsReference`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentInsetsReference", set)
    )]
    pub fn set_content_insets_reference(&self, value: UiContentInsetsReference) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutSection.supplementaryContentInsetsReference`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "supplementaryContentInsetsReference")
    )]
    pub fn supplementary_content_insets_reference(&self) -> UiContentInsetsReference {
        match self.absent {}
    }

    /// Sets `UIKit.NSCollectionLayoutSection.supplementaryContentInsetsReference`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "supplementaryContentInsetsReference", set)
    )]
    pub fn set_supplementary_content_insets_reference(&self, value: UiContentInsetsReference) {
        let _ = value;
        match self.absent {}
    }
}

impl NsCollectionLayoutSection {
    /// `UIKit.NSCollectionLayoutSection.orthogonalScrollingBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "orthogonalScrollingBehavior")
    )]
    pub fn orthogonal_scrolling_behavior(
        &self,
    ) -> UiCollectionLayoutSectionOrthogonalScrollingBehavior {
        match self.absent {}
    }

    /// Sets `UIKit.NSCollectionLayoutSection.orthogonalScrollingBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "orthogonalScrollingBehavior", set)
    )]
    pub fn set_orthogonal_scrolling_behavior(
        &self,
        value: UiCollectionLayoutSectionOrthogonalScrollingBehavior,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutSection.orthogonalScrollingProperties`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "orthogonalScrollingProperties")
    )]
    pub fn orthogonal_scrolling_properties(
        &self,
    ) -> UiCollectionLayoutSectionOrthogonalScrollingProperties {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutSection.boundarySupplementaryItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "boundarySupplementaryItems")
    )]
    pub fn boundary_supplementary_items(&self) -> Vec<NsCollectionLayoutBoundarySupplementaryItem> {
        match self.absent {}
    }

    /// Sets `UIKit.NSCollectionLayoutSection.boundarySupplementaryItems`.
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

    /// `UIKit.NSCollectionLayoutSection.decorationItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "decorationItems"))]
    pub fn decoration_items(&self) -> Vec<NsCollectionLayoutDecorationItem> {
        match self.absent {}
    }

    /// Sets `UIKit.NSCollectionLayoutSection.decorationItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "decorationItems", set))]
    pub fn set_decoration_items(&self, value: &[&NsCollectionLayoutDecorationItem]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutSection.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCollectionLayoutSection {
        main.never()
    }
}

/// `UIKit.NSCollectionLayoutSize`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSCollectionLayoutSize", main_actor)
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

    /// The value, where `object` is a `UIKit.NSCollectionLayoutSize`.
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
    /// `UIKit.NSCollectionLayoutSize.init(widthDimension:heightDimension:)`.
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

    /// `UIKit.NSCollectionLayoutSize.widthDimension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "widthDimension"))]
    pub fn width_dimension(&self) -> NsCollectionLayoutDimension {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutSize.heightDimension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "heightDimension"))]
    pub fn height_dimension(&self) -> NsCollectionLayoutDimension {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutSize.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCollectionLayoutSize {
        main.never()
    }
}
