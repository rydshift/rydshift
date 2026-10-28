// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsDiffableDataSourceSnapshotReference {
    /// `AppKit.NSDiffableDataSourceSnapshotReference.deleteAllItems()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteAllItems()"))]
    pub fn delete_all_items(&self) {
        match self.absent {}
    }

    /// `AppKit.NSDiffableDataSourceSnapshotReference.moveItem(withIdentifier:beforeItemWithIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "moveItem(withIdentifier:beforeItemWithIdentifier:)")
    )]
    pub fn move_item_with_identifier_before_item_with_identifier(
        &self,
        from_identifier: &NsObject,
        to_identifier: &NsObject,
    ) {
        let _ = (from_identifier, to_identifier);
        match self.absent {}
    }

    /// `AppKit.NSDiffableDataSourceSnapshotReference.moveItem(withIdentifier:afterItemWithIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "moveItem(withIdentifier:afterItemWithIdentifier:)")
    )]
    pub fn move_item_with_identifier_after_item_with_identifier(
        &self,
        from_identifier: &NsObject,
        to_identifier: &NsObject,
    ) {
        let _ = (from_identifier, to_identifier);
        match self.absent {}
    }

    /// `AppKit.NSDiffableDataSourceSnapshotReference.reloadItems(withIdentifiers:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "reloadItems(withIdentifiers:)")
    )]
    pub fn reload_items(&self, identifiers: &[&NsObject]) {
        let _ = identifiers;
        match self.absent {}
    }

    /// `AppKit.NSDiffableDataSourceSnapshotReference.appendSections(withIdentifiers:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendSections(withIdentifiers:)")
    )]
    pub fn append_sections(&self, section_identifiers: &[&NsObject]) {
        let _ = section_identifiers;
        match self.absent {}
    }

    /// `AppKit.NSDiffableDataSourceSnapshotReference.insertSections(withIdentifiers:beforeSectionWithIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "insertSections(withIdentifiers:beforeSectionWithIdentifier:)"
        )
    )]
    pub fn insert_sections_with_identifiers_before_section_with_identifier(
        &self,
        section_identifiers: &[&NsObject],
        to_section_identifier: &NsObject,
    ) {
        let _ = (section_identifiers, to_section_identifier);
        match self.absent {}
    }

    /// `AppKit.NSDiffableDataSourceSnapshotReference.insertSections(withIdentifiers:afterSectionWithIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "insertSections(withIdentifiers:afterSectionWithIdentifier:)"
        )
    )]
    pub fn insert_sections_with_identifiers_after_section_with_identifier(
        &self,
        section_identifiers: &[&NsObject],
        to_section_identifier: &NsObject,
    ) {
        let _ = (section_identifiers, to_section_identifier);
        match self.absent {}
    }

    /// `AppKit.NSDiffableDataSourceSnapshotReference.deleteSections(withIdentifiers:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "deleteSections(withIdentifiers:)")
    )]
    pub fn delete_sections(&self, section_identifiers: &[&NsObject]) {
        let _ = section_identifiers;
        match self.absent {}
    }

    /// `AppKit.NSDiffableDataSourceSnapshotReference.moveSection(withIdentifier:beforeSectionWithIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "moveSection(withIdentifier:beforeSectionWithIdentifier:)")
    )]
    pub fn move_section_with_identifier_before_section_with_identifier(
        &self,
        from_section_identifier: &NsObject,
        to_section_identifier: &NsObject,
    ) {
        let _ = (from_section_identifier, to_section_identifier);
        match self.absent {}
    }

    /// `AppKit.NSDiffableDataSourceSnapshotReference.moveSection(withIdentifier:afterSectionWithIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "moveSection(withIdentifier:afterSectionWithIdentifier:)")
    )]
    pub fn move_section_with_identifier_after_section_with_identifier(
        &self,
        from_section_identifier: &NsObject,
        to_section_identifier: &NsObject,
    ) {
        let _ = (from_section_identifier, to_section_identifier);
        match self.absent {}
    }
}

impl NsDiffableDataSourceSnapshotReference {
    /// `AppKit.NSDiffableDataSourceSnapshotReference.reloadSections(withIdentifiers:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "reloadSections(withIdentifiers:)")
    )]
    pub fn reload_sections(&self, section_identifiers: &[&NsObject]) {
        let _ = section_identifiers;
        match self.absent {}
    }

    /// `AppKit.NSDiffableDataSourceSnapshotReference.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDiffableDataSourceSnapshotReference {
        platform.never()
    }
}
