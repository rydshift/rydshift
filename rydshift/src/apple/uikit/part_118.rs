// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionViewCompositionalLayout {
    /// `UIKit.UICollectionViewCompositionalLayout.list(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "list(using:)"))]
    pub fn list(
        main: MainThread,
        configuration: &UiCollectionLayoutListConfiguration,
    ) -> UiCollectionViewCompositionalLayout {
        let _ = configuration;
        main.never()
    }

    /// `UIKit.UICollectionViewCompositionalLayout.init(section:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(section:)"))]
    pub fn with_section(
        main: MainThread,
        section: &NsCollectionLayoutSection,
    ) -> UiCollectionViewCompositionalLayout {
        let _ = section;
        main.never()
    }

    /// `UIKit.UICollectionViewCompositionalLayout.init(section:configuration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(section:configuration:)"))]
    pub fn with_section_configuration(
        main: MainThread,
        section: &NsCollectionLayoutSection,
        configuration: &UiCollectionViewCompositionalLayoutConfiguration,
    ) -> UiCollectionViewCompositionalLayout {
        let _ = (section, configuration);
        main.never()
    }

    /// `UIKit.UICollectionViewCompositionalLayout.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration"))]
    pub fn configuration(&self) -> UiCollectionViewCompositionalLayoutConfiguration {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewCompositionalLayout.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration", set))]
    pub fn set_configuration(&self, value: &UiCollectionViewCompositionalLayoutConfiguration) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewCompositionalLayout.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCollectionViewCompositionalLayout {
        main.never()
    }

    /// `UIKit.UICollectionViewCompositionalLayout.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(
        main: MainThread,
        coder: &NsCoder,
    ) -> Option<UiCollectionViewCompositionalLayout> {
        let _ = coder;
        main.never()
    }
}

/// `UIKit.UICollectionViewCompositionalLayoutConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "UIKit.UICollectionViewCompositionalLayoutConfiguration",
        main_actor
    )
)]
pub struct UiCollectionViewCompositionalLayoutConfiguration {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewCompositionalLayoutConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewCompositionalLayoutConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionViewCompositionalLayoutConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewCompositionalLayoutConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewCompositionalLayoutConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCollectionViewCompositionalLayoutConfiguration {
    /// `UIKit.UICollectionViewCompositionalLayoutConfiguration.scrollDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollDirection"))]
    pub fn scroll_direction(&self) -> UiCollectionViewScrollDirection {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewCompositionalLayoutConfiguration.scrollDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollDirection", set))]
    pub fn set_scroll_direction(&self, value: UiCollectionViewScrollDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewCompositionalLayoutConfiguration.interSectionSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interSectionSpacing"))]
    pub fn inter_section_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewCompositionalLayoutConfiguration.interSectionSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interSectionSpacing", set))]
    pub fn set_inter_section_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewCompositionalLayoutConfiguration.boundarySupplementaryItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "boundarySupplementaryItems")
    )]
    pub fn boundary_supplementary_items(&self) -> Vec<NsCollectionLayoutBoundarySupplementaryItem> {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewCompositionalLayoutConfiguration.boundarySupplementaryItems`.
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

    /// `UIKit.UICollectionViewCompositionalLayoutConfiguration.contentInsetsReference`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInsetsReference"))]
    pub fn content_insets_reference(&self) -> UiContentInsetsReference {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewCompositionalLayoutConfiguration.contentInsetsReference`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentInsetsReference", set)
    )]
    pub fn set_content_insets_reference(&self, value: UiContentInsetsReference) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewCompositionalLayoutConfiguration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCollectionViewCompositionalLayoutConfiguration {
        main.never()
    }
}
