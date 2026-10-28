// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionViewController {
    /// `UIKit.UICollectionViewController.installsStandardGestureForInteractiveMovement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "installsStandardGestureForInteractiveMovement")
    )]
    pub fn installs_standard_gesture_for_interactive_movement(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewController.installsStandardGestureForInteractiveMovement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "installsStandardGestureForInteractiveMovement", set)
    )]
    pub fn set_installs_standard_gesture_for_interactive_movement(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCollectionViewController {
        main.never()
    }
}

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
}

/// `UIKit.UICollectionViewDropPlaceholder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICollectionViewDropPlaceholder", main_actor)
)]
pub struct UiCollectionViewDropPlaceholder {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewDropPlaceholder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewDropPlaceholder {
    /// The value as a `UIKit.UICollectionViewPlaceholder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_collection_view_placeholder(&self) -> UiCollectionViewPlaceholder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionViewDropPlaceholder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewDropPlaceholder> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewDropPlaceholder) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCollectionViewDropPlaceholder {
    /// `UIKit.UICollectionViewDropPlaceholder.init(insertionIndexPath:reuseIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(insertionIndexPath:reuseIdentifier:)")
    )]
    pub fn with_insertion_index_path_reuse_identifier(
        main: MainThread,
        insertion_index_path: &IndexPath,
        reuse_identifier: &str,
    ) -> UiCollectionViewDropPlaceholder {
        let _ = (insertion_index_path, reuse_identifier);
        main.never()
    }
}
