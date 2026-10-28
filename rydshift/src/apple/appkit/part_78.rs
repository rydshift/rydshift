// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCollectionView {
    /// `AppKit.NSCollectionView.elementKindSectionHeader`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "elementKindSectionHeader")
    )]
    pub fn element_kind_section_header(main: MainThread) -> String {
        main.never()
    }

    /// `AppKit.NSCollectionView.elementKindSectionFooter`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "elementKindSectionFooter")
    )]
    pub fn element_kind_section_footer(main: MainThread) -> String {
        main.never()
    }

    /// `AppKit.NSCollectionView.reloadData()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadData()"))]
    pub fn reload_data(&self) {
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.backgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundView"))]
    pub fn background_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionView.backgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundView", set))]
    pub fn set_background_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.backgroundViewScrollsWithContent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundViewScrollsWithContent")
    )]
    pub fn background_view_scrolls_with_content(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionView.backgroundViewScrollsWithContent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundViewScrollsWithContent", set)
    )]
    pub fn set_background_view_scrolls_with_content(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.collectionViewLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collectionViewLayout"))]
    pub fn collection_view_layout(&self) -> Option<NsCollectionViewLayout> {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionView.collectionViewLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collectionViewLayout", set))]
    pub fn set_collection_view_layout(&self, value: Option<&NsCollectionViewLayout>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.layoutAttributesForItem(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "layoutAttributesForItem(at:)")
    )]
    pub fn layout_attributes_for_item(
        &self,
        index_path: &IndexPath,
    ) -> Option<NsCollectionViewLayoutAttributes> {
        let _ = index_path;
        match self.absent {}
    }
}

impl NsCollectionView {
    /// `AppKit.NSCollectionView.frameForItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "frameForItem(at:)"))]
    pub fn frame_for_item_at(&self, index: isize) -> CgRect {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.frameForItem(at:withNumberOfItems:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "frameForItem(at:withNumberOfItems:)")
    )]
    pub fn frame_for_item_at_with_number_of_items(
        &self,
        index: isize,
        number_of_items: isize,
    ) -> CgRect {
        let _ = (index, number_of_items);
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.backgroundColors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColors"))]
    pub fn background_colors(&self) -> Option<Vec<NsColor>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionView.backgroundColors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColors", set))]
    pub fn set_background_colors(&self, value: Option<&[&NsColor]>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.numberOfSections`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfSections"))]
    pub fn number_of_sections(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.numberOfItems(inSection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "numberOfItems(inSection:)"))]
    pub fn number_of_items(&self, section: isize) -> isize {
        let _ = section;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.isFirstResponder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFirstResponder"))]
    pub fn is_first_responder(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.isSelectable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelectable"))]
    pub fn is_selectable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionView.isSelectable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelectable", set))]
    pub fn set_is_selectable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.allowsEmptySelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsEmptySelection"))]
    pub fn allows_empty_selection(&self) -> bool {
        match self.absent {}
    }
}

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
