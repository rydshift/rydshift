// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDiffableDataSourceSnapshotReference {
    /// `UIKit.NSDiffableDataSourceSnapshotReference.deleteAllItems()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteAllItems()"))]
    pub fn delete_all_items(&self) {
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSnapshotReference.moveItem(withIdentifier:beforeItemWithIdentifier:)`.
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

    /// `UIKit.NSDiffableDataSourceSnapshotReference.moveItem(withIdentifier:afterItemWithIdentifier:)`.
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

    /// `UIKit.NSDiffableDataSourceSnapshotReference.reloadItems(withIdentifiers:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "reloadItems(withIdentifiers:)")
    )]
    pub fn reload_items(&self, identifiers: &[&NsObject]) {
        let _ = identifiers;
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSnapshotReference.reconfigureItems(withIdentifiers:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "reconfigureItems(withIdentifiers:)")
    )]
    pub fn reconfigure_items(&self, identifiers: &[&NsObject]) {
        let _ = identifiers;
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSnapshotReference.appendSections(withIdentifiers:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendSections(withIdentifiers:)")
    )]
    pub fn append_sections(&self, section_identifiers: &[&NsObject]) {
        let _ = section_identifiers;
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSnapshotReference.insertSections(withIdentifiers:beforeSectionWithIdentifier:)`.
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

    /// `UIKit.NSDiffableDataSourceSnapshotReference.insertSections(withIdentifiers:afterSectionWithIdentifier:)`.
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

    /// `UIKit.NSDiffableDataSourceSnapshotReference.deleteSections(withIdentifiers:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "deleteSections(withIdentifiers:)")
    )]
    pub fn delete_sections(&self, section_identifiers: &[&NsObject]) {
        let _ = section_identifiers;
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSnapshotReference.moveSection(withIdentifier:beforeSectionWithIdentifier:)`.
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
}

impl NsDiffableDataSourceSnapshotReference {
    /// `UIKit.NSDiffableDataSourceSnapshotReference.moveSection(withIdentifier:afterSectionWithIdentifier:)`.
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

    /// `UIKit.NSDiffableDataSourceSnapshotReference.reloadSections(withIdentifiers:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "reloadSections(withIdentifiers:)")
    )]
    pub fn reload_sections(&self, section_identifiers: &[&NsObject]) {
        let _ = section_identifiers;
        match self.absent {}
    }

    /// `UIKit.NSDiffableDataSourceSnapshotReference.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDiffableDataSourceSnapshotReference {
        platform.never()
    }
}

/// `UIKit.NSDirectionalEdgeInsets`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(record = "UIKit.NSDirectionalEdgeInsets")
)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct NsDirectionalEdgeInsets {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "top"))]
    pub top: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "leading"))]
    pub leading: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "bottom"))]
    pub bottom: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "trailing"))]
    pub trailing: f64,
}

impl NsDirectionalEdgeInsets {
    /// `UIKit.NSDirectionalEdgeInsets.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDirectionalEdgeInsets {
        platform.never()
    }

    /// `UIKit.NSDirectionalEdgeInsets.zero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zero"))]
    pub fn zero(platform: Platform) -> NsDirectionalEdgeInsets {
        platform.never()
    }
}

/// `UIKit.NSDirectionalRectEdge`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSDirectionalRectEdge", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDirectionalRectEdge(pub usize);

impl std::ops::BitOr for NsDirectionalRectEdge {
    type Output = NsDirectionalRectEdge;

    fn bitor(self, other: NsDirectionalRectEdge) -> NsDirectionalRectEdge {
        NsDirectionalRectEdge(self.0 | other.0)
    }
}

impl NsDirectionalRectEdge {
    /// `UIKit.NSDirectionalRectEdge.top`.
    pub const TOP: NsDirectionalRectEdge = NsDirectionalRectEdge(1);

    /// `UIKit.NSDirectionalRectEdge.leading`.
    pub const LEADING: NsDirectionalRectEdge = NsDirectionalRectEdge(2);

    /// `UIKit.NSDirectionalRectEdge.bottom`.
    pub const BOTTOM: NsDirectionalRectEdge = NsDirectionalRectEdge(4);

    /// `UIKit.NSDirectionalRectEdge.trailing`.
    pub const TRAILING: NsDirectionalRectEdge = NsDirectionalRectEdge(8);

    /// `UIKit.NSDirectionalRectEdge.all`.
    pub const ALL: NsDirectionalRectEdge = NsDirectionalRectEdge(15);
}

/// `Foundation.NSItemProvider.PreferredPresentationStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSItemProvider.PreferredPresentationStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsItemProviderPreferredPresentationStyle(pub isize);

impl NsItemProviderPreferredPresentationStyle {
    /// `Foundation.NSItemProvider.PreferredPresentationStyle.unspecified`.
    pub const UNSPECIFIED: NsItemProviderPreferredPresentationStyle =
        NsItemProviderPreferredPresentationStyle(0);

    /// `Foundation.NSItemProvider.PreferredPresentationStyle.inline`.
    pub const INLINE: NsItemProviderPreferredPresentationStyle =
        NsItemProviderPreferredPresentationStyle(1);

    /// `Foundation.NSItemProvider.PreferredPresentationStyle.attachment`.
    pub const ATTACHMENT: NsItemProviderPreferredPresentationStyle =
        NsItemProviderPreferredPresentationStyle(2);
}
