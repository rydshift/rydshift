// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.NSCollectionLayoutVisibleItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.NSCollectionLayoutVisibleItem", main_actor)
)]
pub struct AnyNsCollectionLayoutVisibleItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyNsCollectionLayoutVisibleItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyNsCollectionLayoutVisibleItem {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsCollectionLayoutVisibleItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.NSDataAsset`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSDataAsset"))]
pub struct NsDataAsset {
    pub(crate) absent: Absent,
}

impl Clone for NsDataAsset {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDataAsset {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSDataAsset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDataAsset> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDataAsset) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDataAsset {
    /// `UIKit.NSDataAsset.data`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "data"))]
    pub fn data(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `UIKit.NSDataAsset.typeIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "typeIdentifier"))]
    pub fn type_identifier(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.NSDataAsset.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDataAsset {
        platform.never()
    }
}

/// `UIKit.NSDiffableDataSourceSectionSnapshotReference`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSDiffableDataSourceSectionSnapshotReference")
)]
pub struct NsDiffableDataSourceSectionSnapshotReference {
    pub(crate) absent: Absent,
}

impl Clone for NsDiffableDataSourceSectionSnapshotReference {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDiffableDataSourceSectionSnapshotReference {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSDiffableDataSourceSectionSnapshotReference`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDiffableDataSourceSectionSnapshotReference> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDiffableDataSourceSectionSnapshotReference) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDiffableDataSourceSectionSnapshotReference {
    /// `UIKit.NSDiffableDataSourceSectionSnapshotReference.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDiffableDataSourceSectionSnapshotReference {
        platform.never()
    }

    /// `UIKit.NSDiffableDataSourceSectionSnapshotReference.appendItems(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendItems(_:)"))]
    pub fn append_items(&self, items: &[&NsObject]) {
        let _ = items;
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSectionSnapshotReference.appendItems(_:intoParentItem:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendItems(_:intoParentItem:)")
    )]
    pub fn append_items_into_parent_item(
        &self,
        items: &[&NsObject],
        parent_item: Option<&NsObject>,
    ) {
        let _ = (items, parent_item);
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSectionSnapshotReference.insertItems(_:beforeItem:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertItems(_:beforeItem:)"))]
    pub fn insert_items_before_item(&self, items: &[&NsObject], before_identifier: &NsObject) {
        let _ = (items, before_identifier);
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSectionSnapshotReference.insertItems(_:afterItem:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertItems(_:afterItem:)"))]
    pub fn insert_items_after_item(&self, items: &[&NsObject], after_identifier: &NsObject) {
        let _ = (items, after_identifier);
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSectionSnapshotReference.deleteItems(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteItems(_:)"))]
    pub fn delete_items(&self, items: &[&NsObject]) {
        let _ = items;
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSectionSnapshotReference.deleteAllItems()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteAllItems()"))]
    pub fn delete_all_items(&self) {
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSectionSnapshotReference.expandItems(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "expandItems(_:)"))]
    pub fn expand_items(&self, items: &[&NsObject]) {
        let _ = items;
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSectionSnapshotReference.collapseItems(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "collapseItems(_:)"))]
    pub fn collapse_items(&self, items: &[&NsObject]) {
        let _ = items;
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSectionSnapshotReference.replaceChildren(ofParentItem:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "replaceChildren(ofParentItem:with:)")
    )]
    pub fn replace_children(
        &self,
        parent_item: &NsObject,
        snapshot: &NsDiffableDataSourceSectionSnapshotReference,
    ) {
        let _ = (parent_item, snapshot);
        match self.absent {}
    }
}
