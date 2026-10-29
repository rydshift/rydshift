// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UICollectionViewDiffableDataSourceReference`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "UIKit.UICollectionViewDiffableDataSourceReference",
        main_actor
    )
)]
pub struct UiCollectionViewDiffableDataSourceReference {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewDiffableDataSourceReference {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewDiffableDataSourceReference {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionViewDiffableDataSourceReference`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewDiffableDataSourceReference> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewDiffableDataSourceReference) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCollectionViewDiffableDataSourceReference {
    /// `UIKit.UICollectionViewDiffableDataSourceReference.snapshot()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "snapshot()"))]
    pub fn snapshot(&self) -> NsDiffableDataSourceSnapshotReference {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewDiffableDataSourceReference.applySnapshot(_:animatingDifferences:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "applySnapshot(_:animatingDifferences:)")
    )]
    pub fn apply_snapshot_animating_differences(
        &self,
        snapshot: &NsDiffableDataSourceSnapshotReference,
        animating_differences: bool,
    ) {
        let _ = (snapshot, animating_differences);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewDiffableDataSourceReference.applySnapshot(usingReloadData:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "applySnapshot(usingReloadData:)")
    )]
    pub fn apply_snapshot_using_reload_data(
        &self,
        snapshot: &NsDiffableDataSourceSnapshotReference,
    ) {
        let _ = snapshot;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewDiffableDataSourceReference.index(forSectionIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "index(forSectionIdentifier:)")
    )]
    pub fn index_(&self, identifier: &NsObject) -> isize {
        let _ = identifier;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewDiffableDataSourceReference.indexPath(forItemIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexPath(forItemIdentifier:)")
    )]
    pub fn index_path(&self, identifier: &NsObject) -> Option<IndexPath> {
        let _ = identifier;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewDiffableDataSourceReference.applySnapshot(_:toSection:animatingDifferences:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "applySnapshot(_:toSection:animatingDifferences:)")
    )]
    pub fn apply_snapshot_to_section_animating_differences(
        &self,
        snapshot: &NsDiffableDataSourceSectionSnapshotReference,
        section_identifier: &NsObject,
        animating_differences: bool,
    ) {
        let _ = (snapshot, section_identifier, animating_differences);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewDiffableDataSourceReference.snapshot(forSection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "snapshot(forSection:)"))]
    pub fn snapshot_for_section(
        &self,
        section: &NsObject,
    ) -> NsDiffableDataSourceSectionSnapshotReference {
        let _ = section;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewDiffableDataSourceReference.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCollectionViewDiffableDataSourceReference {
        main.never()
    }

    /// `UIKit.UICollectionViewDiffableDataSourceReference.collectionView(_:numberOfItemsInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:numberOfItemsInSection:)")
    )]
    pub fn collection_view_number_of_items_in_section(
        &self,
        collection_view: &UiCollectionView,
        section: isize,
    ) -> isize {
        let _ = (collection_view, section);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewDiffableDataSourceReference.collectionView(_:cellForItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:cellForItemAt:)")
    )]
    pub fn collection_view_cell_for_item_at(
        &self,
        collection_view: &UiCollectionView,
        index_path: &IndexPath,
    ) -> UiCollectionViewCell {
        let _ = (collection_view, index_path);
        match self.absent {}
    }
}

impl UiCollectionViewDiffableDataSourceReference {
    /// `UIKit.UICollectionViewDiffableDataSourceReference.numberOfSections(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "numberOfSections(in:)"))]
    pub fn number_of_sections(&self, collection_view: &UiCollectionView) -> isize {
        let _ = collection_view;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewDiffableDataSourceReference.collectionView(_:viewForSupplementaryElementOfKind:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:viewForSupplementaryElementOfKind:at:)")
    )]
    pub fn collection_view_view_for_supplementary_element_of_kind_at(
        &self,
        collection_view: &UiCollectionView,
        kind: &str,
        index_path: &IndexPath,
    ) -> UiCollectionReusableView {
        let _ = (collection_view, kind, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewDiffableDataSourceReference.collectionView(_:canMoveItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:canMoveItemAt:)")
    )]
    pub fn collection_view_can_move_item_at(
        &self,
        collection_view: &UiCollectionView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (collection_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewDiffableDataSourceReference.collectionView(_:moveItemAt:to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:moveItemAt:to:)")
    )]
    pub fn collection_view_move_item_at_to(
        &self,
        collection_view: &UiCollectionView,
        source_index_path: &IndexPath,
        destination_index_path: &IndexPath,
    ) {
        let _ = (collection_view, source_index_path, destination_index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewDiffableDataSourceReference.indexTitles(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexTitles(for:)"))]
    pub fn index_titles(&self, collection_view: &UiCollectionView) -> Option<Vec<String>> {
        let _ = collection_view;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewDiffableDataSourceReference.collectionView(_:indexPathForIndexTitle:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:indexPathForIndexTitle:at:)")
    )]
    pub fn collection_view_index_path_for_index_title_at(
        &self,
        collection_view: &UiCollectionView,
        title: &str,
        index: isize,
    ) -> IndexPath {
        let _ = (collection_view, title, index);
        match self.absent {}
    }
}
