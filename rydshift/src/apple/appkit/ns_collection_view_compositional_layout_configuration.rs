// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `AppKit.NSCollectionViewDiffableDataSourceReference`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionViewDiffableDataSourceReference")
)]
pub struct NsCollectionViewDiffableDataSourceReference {
    pub(crate) absent: Absent,
}

impl Clone for NsCollectionViewDiffableDataSourceReference {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsCollectionViewDiffableDataSourceReference {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionViewDiffableDataSourceReference`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionViewDiffableDataSourceReference> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionViewDiffableDataSourceReference) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionViewDiffableDataSourceReference {
    /// `AppKit.NSCollectionViewDiffableDataSourceReference.snapshot()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "snapshot()"))]
    pub fn snapshot(&self) -> NsDiffableDataSourceSnapshotReference {
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewDiffableDataSourceReference.applySnapshot(_:animatingDifferences:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "applySnapshot(_:animatingDifferences:)")
    )]
    pub fn apply_snapshot(
        &self,
        snapshot: &NsDiffableDataSourceSnapshotReference,
        animating_differences: bool,
    ) {
        let _ = (snapshot, animating_differences);
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewDiffableDataSourceReference.indexPath(forItemIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexPath(forItemIdentifier:)")
    )]
    pub fn index_path(&self, identifier: &NsObject) -> Option<IndexPath> {
        let _ = identifier;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewDiffableDataSourceReference.collectionView(_:numberOfItemsInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:numberOfItemsInSection:)", main_actor)
    )]
    pub fn collection_view_number_of_items_in_section(
        &self,
        main: MainThread,
        collection_view: &NsCollectionView,
        section: isize,
    ) -> isize {
        let _ = (collection_view, section);
        main.never()
    }

    /// `AppKit.NSCollectionViewDiffableDataSourceReference.collectionView(_:itemForRepresentedObjectAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:itemForRepresentedObjectAt:)", main_actor)
    )]
    pub fn collection_view_item_for_represented_object_at(
        &self,
        main: MainThread,
        collection_view: &NsCollectionView,
        index_path: &IndexPath,
    ) -> NsCollectionViewItem {
        let _ = (collection_view, index_path);
        main.never()
    }

    /// `AppKit.NSCollectionViewDiffableDataSourceReference.numberOfSections(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "numberOfSections(in:)", main_actor)
    )]
    pub fn number_of_sections(
        &self,
        main: MainThread,
        collection_view: &NsCollectionView,
    ) -> isize {
        let _ = collection_view;
        main.never()
    }
}

/// `AppKit.NSCollectionView.DropOperation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSCollectionView.DropOperation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsCollectionViewDropOperation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "on"))]
    On,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "before"))]
    Before,
}
