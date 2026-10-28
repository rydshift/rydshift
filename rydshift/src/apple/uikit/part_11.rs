// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDiffableDataSourceSectionSnapshotReference {
    /// `UIKit.NSDiffableDataSourceSectionSnapshotReference.insert(_:beforeItem:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insert(_:beforeItem:)"))]
    pub fn insert(&self, snapshot: &NsDiffableDataSourceSectionSnapshotReference, item: &NsObject) {
        let _ = (snapshot, item);
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSectionSnapshotReference.isExpanded(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isExpanded(_:)"))]
    pub fn is_expanded(&self, item: &NsObject) -> bool {
        let _ = item;
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSectionSnapshotReference.isVisible(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isVisible(_:)"))]
    pub fn is_visible(&self, item: &NsObject) -> bool {
        let _ = item;
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSectionSnapshotReference.containsItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "containsItem(_:)"))]
    pub fn contains_item(&self, item: &NsObject) -> bool {
        let _ = item;
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSectionSnapshotReference.level(ofItem:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "level(ofItem:)"))]
    pub fn level(&self, item: &NsObject) -> isize {
        let _ = item;
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSectionSnapshotReference.index(ofItem:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(ofItem:)"))]
    pub fn index_(&self, item: &NsObject) -> isize {
        let _ = item;
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSectionSnapshotReference.ofParentItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "ofParentItem(_:)"))]
    pub fn of_parent_item(
        &self,
        parent_item: &NsObject,
    ) -> NsDiffableDataSourceSectionSnapshotReference {
        let _ = parent_item;
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSectionSnapshotReference.ofParentItem(_:includingParentItem:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "ofParentItem(_:includingParentItem:)")
    )]
    pub fn of_parent_item_including_parent_item(
        &self,
        parent_item: &NsObject,
        including_parent_item: bool,
    ) -> NsDiffableDataSourceSectionSnapshotReference {
        let _ = (parent_item, including_parent_item);
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSectionSnapshotReference.visualDescription()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "visualDescription()"))]
    pub fn visual_description(&self) -> String {
        match self.absent {}
    }
}

/// `UIKit.NSDiffableDataSourceSnapshotReference`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSDiffableDataSourceSnapshotReference")
)]
pub struct NsDiffableDataSourceSnapshotReference {
    pub(crate) absent: Absent,
}

impl Clone for NsDiffableDataSourceSnapshotReference {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDiffableDataSourceSnapshotReference {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSDiffableDataSourceSnapshotReference`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDiffableDataSourceSnapshotReference> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDiffableDataSourceSnapshotReference) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDiffableDataSourceSnapshotReference {
    /// `UIKit.NSDiffableDataSourceSnapshotReference.numberOfItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfItems"))]
    pub fn number_of_items(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSnapshotReference.numberOfSections`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfSections"))]
    pub fn number_of_sections(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSnapshotReference.numberOfItems(inSection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "numberOfItems(inSection:)"))]
    pub fn number_of_items_in_section(&self, section_identifier: &NsObject) -> isize {
        let _ = section_identifier;
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSnapshotReference.index(ofItemIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(ofItemIdentifier:)"))]
    pub fn index_of_item_identifier(&self, item_identifier: &NsObject) -> isize {
        let _ = item_identifier;
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSnapshotReference.index(ofSectionIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(ofSectionIdentifier:)"))]
    pub fn index_of_section_identifier(&self, section_identifier: &NsObject) -> isize {
        let _ = section_identifier;
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSnapshotReference.appendItems(withIdentifiers:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendItems(withIdentifiers:)")
    )]
    pub fn append_items_with_identifiers(&self, identifiers: &[&NsObject]) {
        let _ = identifiers;
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSnapshotReference.appendItems(withIdentifiers:intoSectionWithIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendItems(withIdentifiers:intoSectionWithIdentifier:)")
    )]
    pub fn append_items_with_identifiers_into_section_with_identifier(
        &self,
        identifiers: &[&NsObject],
        section_identifier: &NsObject,
    ) {
        let _ = (identifiers, section_identifier);
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSnapshotReference.insertItems(withIdentifiers:beforeItemWithIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertItems(withIdentifiers:beforeItemWithIdentifier:)")
    )]
    pub fn insert_items_with_identifiers_before_item_with_identifier(
        &self,
        identifiers: &[&NsObject],
        item_identifier: &NsObject,
    ) {
        let _ = (identifiers, item_identifier);
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSnapshotReference.insertItems(withIdentifiers:afterItemWithIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertItems(withIdentifiers:afterItemWithIdentifier:)")
    )]
    pub fn insert_items_with_identifiers_after_item_with_identifier(
        &self,
        identifiers: &[&NsObject],
        item_identifier: &NsObject,
    ) {
        let _ = (identifiers, item_identifier);
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSnapshotReference.deleteItems(withIdentifiers:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "deleteItems(withIdentifiers:)")
    )]
    pub fn delete_items(&self, identifiers: &[&NsObject]) {
        let _ = identifiers;
        match self.absent {}
    }
}
