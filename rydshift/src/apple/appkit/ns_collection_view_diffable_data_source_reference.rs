// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    rydshift_tool::apple(raw = "AppKit.NSCollectionView.DropOperation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCollectionViewDropOperation(pub isize);

impl NsCollectionViewDropOperation {
    /// `AppKit.NSCollectionView.DropOperation.on`.
    pub const ON: NsCollectionViewDropOperation = NsCollectionViewDropOperation(0);

    /// `AppKit.NSCollectionView.DropOperation.before`.
    pub const BEFORE: NsCollectionViewDropOperation = NsCollectionViewDropOperation(1);
}

/// `any AppKit.NSCollectionViewElement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSCollectionViewElement")
)]
pub struct AnyNsCollectionViewElement {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsCollectionViewElement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsCollectionViewElement {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsCollectionViewElement) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSCollectionViewFlowLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionViewFlowLayout", main_actor)
)]
pub struct NsCollectionViewFlowLayout {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionViewFlowLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionViewFlowLayout {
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

    /// The value, where `object` is a `AppKit.NSCollectionViewFlowLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionViewFlowLayout> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionViewFlowLayout) -> bool {
        let _ = other;
        match self.absent {}
    }
}
