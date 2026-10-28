// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCollectionView {
    /// Sets `AppKit.NSCollectionView.allowsEmptySelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsEmptySelection", set))]
    pub fn set_allows_empty_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.allowsMultipleSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsMultipleSelection"))]
    pub fn allows_multiple_selection(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionView.allowsMultipleSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsMultipleSelection", set)
    )]
    pub fn set_allows_multiple_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.selectionIndexes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionIndexes"))]
    pub fn selection_indexes(&self) -> IndexSet {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionView.selectionIndexes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionIndexes", set))]
    pub fn set_selection_indexes(&self, value: &IndexSet) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.selectAll(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectAll(_:)"))]
    pub fn select_all(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.deselectAll(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deselectAll(_:)"))]
    pub fn deselect_all(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.register(_:forItemWithIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "register(_:forItemWithIdentifier:)")
    )]
    pub fn register(&self, nib: Option<&NsNib>, identifier: &NsUserInterfaceItemIdentifier) {
        let _ = (nib, identifier);
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.makeItem(withIdentifier:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeItem(withIdentifier:for:)")
    )]
    pub fn make_item(
        &self,
        identifier: &NsUserInterfaceItemIdentifier,
        index_path: &IndexPath,
    ) -> NsCollectionViewItem {
        let _ = (identifier, index_path);
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.item(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "item(at:)"))]
    pub fn item_at_isize(&self, index: isize) -> Option<NsCollectionViewItem> {
        let _ = index;
        match self.absent {}
    }
}

impl NsCollectionView {
    /// `AppKit.NSCollectionView.item(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "item(at:)"))]
    pub fn item_at_index_path(&self, index_path: &IndexPath) -> Option<NsCollectionViewItem> {
        let _ = index_path;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.visibleItems()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "visibleItems()"))]
    pub fn visible_items(&self) -> Vec<NsCollectionViewItem> {
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.indexPath(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexPath(for:)"))]
    pub fn index_path(&self, item: &NsCollectionViewItem) -> Option<IndexPath> {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.indexPathForItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexPathForItem(at:)"))]
    pub fn index_path_for_item(&self, point: CgPoint) -> Option<IndexPath> {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.insertSections(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertSections(_:)"))]
    pub fn insert_sections(&self, sections: &IndexSet) {
        let _ = sections;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.deleteSections(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteSections(_:)"))]
    pub fn delete_sections(&self, sections: &IndexSet) {
        let _ = sections;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.reloadSections(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadSections(_:)"))]
    pub fn reload_sections(&self, sections: &IndexSet) {
        let _ = sections;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.moveSection(_:toSection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveSection(_:toSection:)"))]
    pub fn move_section(&self, section: isize, new_section: isize) {
        let _ = (section, new_section);
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.moveItem(at:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveItem(at:to:)"))]
    pub fn move_item(&self, index_path: &IndexPath, new_index_path: &IndexPath) {
        let _ = (index_path, new_index_path);
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.toggleSectionCollapse(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toggleSectionCollapse(_:)"))]
    pub fn toggle_section_collapse(&self, sender: &NsObject) {
        let _ = sender;
        match self.absent {}
    }
}
