// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `AppKit.NSDirectionalEdgeInsets`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSDirectionalEdgeInsets")
)]
pub struct NsDirectionalEdgeInsets {
    pub(crate) absent: Absent,
}

impl Clone for NsDirectionalEdgeInsets {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDirectionalEdgeInsets {
    /// `AppKit.NSDirectionalEdgeInsets.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDirectionalEdgeInsets {
        platform.never()
    }

    /// `AppKit.NSDirectionalEdgeInsets.init(top:leading:bottom:trailing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(top:leading:bottom:trailing:)")
    )]
    pub fn with_top_leading_bottom_trailing(
        platform: Platform,
        top: f64,
        leading: f64,
        bottom: f64,
        trailing: f64,
    ) -> NsDirectionalEdgeInsets {
        let _ = (top, leading, bottom, trailing);
        platform.never()
    }

    /// `AppKit.NSDirectionalEdgeInsets.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "top"))]
    pub fn top(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSDirectionalEdgeInsets.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "top", set))]
    pub fn set_top(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDirectionalEdgeInsets.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leading"))]
    pub fn leading(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSDirectionalEdgeInsets.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leading", set))]
    pub fn set_leading(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDirectionalEdgeInsets.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottom"))]
    pub fn bottom(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSDirectionalEdgeInsets.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottom", set))]
    pub fn set_bottom(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDirectionalEdgeInsets.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailing"))]
    pub fn trailing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSDirectionalEdgeInsets.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailing", set))]
    pub fn set_trailing(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}
