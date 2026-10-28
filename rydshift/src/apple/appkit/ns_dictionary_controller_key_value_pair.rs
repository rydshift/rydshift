// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSDictionaryControllerKeyValuePair`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSDictionaryControllerKeyValuePair")
)]
pub struct NsDictionaryControllerKeyValuePair {
    pub(crate) absent: Absent,
}

impl Clone for NsDictionaryControllerKeyValuePair {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDictionaryControllerKeyValuePair {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSDictionaryControllerKeyValuePair`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDictionaryControllerKeyValuePair> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDictionaryControllerKeyValuePair) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDictionaryControllerKeyValuePair {
    /// `AppKit.NSDictionaryControllerKeyValuePair.key`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "key"))]
    pub fn key(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDictionaryControllerKeyValuePair.key`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "key", set))]
    pub fn set_key(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDictionaryControllerKeyValuePair.localizedKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedKey"))]
    pub fn localized_key(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDictionaryControllerKeyValuePair.localizedKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedKey", set))]
    pub fn set_localized_key(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDictionaryControllerKeyValuePair.isExplicitlyIncluded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExplicitlyIncluded"))]
    pub fn is_explicitly_included(&self) -> bool {
        match self.absent {}
    }
}

/// `AppKit.NSDiffableDataSourceSnapshotReference`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSDiffableDataSourceSnapshotReference")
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

    /// The value, where `object` is a `AppKit.NSDiffableDataSourceSnapshotReference`.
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
    /// `AppKit.NSDiffableDataSourceSnapshotReference.numberOfItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfItems"))]
    pub fn number_of_items(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSDiffableDataSourceSnapshotReference.numberOfSections`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfSections"))]
    pub fn number_of_sections(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSDiffableDataSourceSnapshotReference.numberOfItems(inSection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "numberOfItems(inSection:)"))]
    pub fn number_of_items_in_section(&self, section_identifier: &NsObject) -> isize {
        let _ = section_identifier;
        match self.absent {}
    }

    /// `AppKit.NSDiffableDataSourceSnapshotReference.index(ofItemIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(ofItemIdentifier:)"))]
    pub fn index_of_item_identifier(&self, item_identifier: &NsObject) -> isize {
        let _ = item_identifier;
        match self.absent {}
    }

    /// `AppKit.NSDiffableDataSourceSnapshotReference.index(ofSectionIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(ofSectionIdentifier:)"))]
    pub fn index_of_section_identifier(&self, section_identifier: &NsObject) -> isize {
        let _ = section_identifier;
        match self.absent {}
    }

    /// `AppKit.NSDiffableDataSourceSnapshotReference.appendItems(withIdentifiers:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendItems(withIdentifiers:)")
    )]
    pub fn append_items_with_identifiers(&self, identifiers: &[&NsObject]) {
        let _ = identifiers;
        match self.absent {}
    }

    /// `AppKit.NSDiffableDataSourceSnapshotReference.appendItems(withIdentifiers:intoSectionWithIdentifier:)`.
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

    /// `AppKit.NSDiffableDataSourceSnapshotReference.insertItems(withIdentifiers:beforeItemWithIdentifier:)`.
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

    /// `AppKit.NSDiffableDataSourceSnapshotReference.insertItems(withIdentifiers:afterItemWithIdentifier:)`.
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

    /// `AppKit.NSDiffableDataSourceSnapshotReference.deleteItems(withIdentifiers:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "deleteItems(withIdentifiers:)")
    )]
    pub fn delete_items(&self, identifiers: &[&NsObject]) {
        let _ = identifiers;
        match self.absent {}
    }
}
