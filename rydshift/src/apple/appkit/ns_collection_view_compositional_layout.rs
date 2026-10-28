// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSCollectionViewCompositionalLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionViewCompositionalLayout", main_actor)
)]
pub struct NsCollectionViewCompositionalLayout {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionViewCompositionalLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionViewCompositionalLayout {
    /// The value as a `AppKit.NSCollectionViewLayout`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_collection_view_layout(&self) -> NsCollectionViewLayout {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionViewCompositionalLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionViewCompositionalLayout> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionViewCompositionalLayout) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionViewCompositionalLayout {
    /// `AppKit.NSCollectionViewCompositionalLayout.init(section:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(section:)"))]
    pub fn with_section(
        main: MainThread,
        section: &NsCollectionLayoutSection,
    ) -> NsCollectionViewCompositionalLayout {
        let _ = section;
        main.never()
    }

    /// `AppKit.NSCollectionViewCompositionalLayout.init(section:configuration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(section:configuration:)"))]
    pub fn with_section_configuration(
        main: MainThread,
        section: &NsCollectionLayoutSection,
        configuration: &NsCollectionViewCompositionalLayoutConfiguration,
    ) -> NsCollectionViewCompositionalLayout {
        let _ = (section, configuration);
        main.never()
    }

    /// `AppKit.NSCollectionViewCompositionalLayout.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration"))]
    pub fn configuration(&self) -> NsCollectionViewCompositionalLayoutConfiguration {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewCompositionalLayout.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration", set))]
    pub fn set_configuration(&self, value: &NsCollectionViewCompositionalLayoutConfiguration) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewCompositionalLayout.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(
        main: MainThread,
        coder: &NsCoder,
    ) -> Option<NsCollectionViewCompositionalLayout> {
        let _ = coder;
        main.never()
    }
}

/// `AppKit.NSCollectionViewCompositionalLayoutConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "AppKit.NSCollectionViewCompositionalLayoutConfiguration",
        main_actor
    )
)]
pub struct NsCollectionViewCompositionalLayoutConfiguration {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionViewCompositionalLayoutConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionViewCompositionalLayoutConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionViewCompositionalLayoutConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionViewCompositionalLayoutConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionViewCompositionalLayoutConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionViewCompositionalLayoutConfiguration {
    /// `AppKit.NSCollectionViewCompositionalLayoutConfiguration.scrollDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollDirection"))]
    pub fn scroll_direction(&self) -> NsCollectionViewScrollDirection {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewCompositionalLayoutConfiguration.scrollDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollDirection", set))]
    pub fn set_scroll_direction(&self, value: NsCollectionViewScrollDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewCompositionalLayoutConfiguration.interSectionSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interSectionSpacing"))]
    pub fn inter_section_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewCompositionalLayoutConfiguration.interSectionSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interSectionSpacing", set))]
    pub fn set_inter_section_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewCompositionalLayoutConfiguration.boundarySupplementaryItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "boundarySupplementaryItems")
    )]
    pub fn boundary_supplementary_items(&self) -> Vec<NsCollectionLayoutBoundarySupplementaryItem> {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewCompositionalLayoutConfiguration.boundarySupplementaryItems`.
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

    /// `AppKit.NSCollectionViewCompositionalLayoutConfiguration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCollectionViewCompositionalLayoutConfiguration {
        main.never()
    }
}

/// `any AppKit.NSCollectionViewDataSource`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSCollectionViewDataSource")
)]
pub struct AnyNsCollectionViewDataSource {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsCollectionViewDataSource {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsCollectionViewDataSource {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsCollectionViewDataSource) -> bool {
        let _ = other;
        match self.absent {}
    }
}
