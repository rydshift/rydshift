// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPopUpButton {
    /// Sets `AppKit.NSPopUpButton.usesItemFromMenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesItemFromMenu", set))]
    pub fn set_uses_item_from_menu(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.altersStateOfSelectedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "altersStateOfSelectedItem"))]
    pub fn alters_state_of_selected_item(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopUpButton.altersStateOfSelectedItem`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "altersStateOfSelectedItem", set)
    )]
    pub fn set_alters_state_of_selected_item(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.addItem(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addItem(withTitle:)"))]
    pub fn add_item(&self, title: &str) {
        let _ = title;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.addItems(withTitles:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addItems(withTitles:)"))]
    pub fn add_items(&self, item_titles: &[&str]) {
        let _ = item_titles;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.insertItem(withTitle:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertItem(withTitle:at:)"))]
    pub fn insert_item(&self, title: &str, index: isize) {
        let _ = (title, index);
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.removeItem(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(withTitle:)"))]
    pub fn remove_item_with_title(&self, title: &str) {
        let _ = title;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.removeItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(at:)"))]
    pub fn remove_item_at(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.removeAllItems()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllItems()"))]
    pub fn remove_all_items(&self) {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.itemArray`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemArray"))]
    pub fn item_array(&self) -> Vec<NsMenuItem> {
        match self.absent {}
    }
}

impl NsPopUpButton {
    /// `AppKit.NSPopUpButton.numberOfItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfItems"))]
    pub fn number_of_items(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.index(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(of:)"))]
    pub fn index_(&self, item: &NsMenuItem) -> isize {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.indexOfItem(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexOfItem(withTitle:)"))]
    pub fn index_of_item_with_title(&self, title: &str) -> isize {
        let _ = title;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.indexOfItem(withTag:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexOfItem(withTag:)"))]
    pub fn index_of_item_with_tag(&self, tag: isize) -> isize {
        let _ = tag;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.indexOfItem(withRepresentedObject:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexOfItem(withRepresentedObject:)")
    )]
    pub fn index_of_item_with_represented_object(&self, obj: Option<&NsObject>) -> isize {
        let _ = obj;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.item(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "item(at:)"))]
    pub fn item_at(&self, index: isize) -> Option<NsMenuItem> {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.item(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "item(withTitle:)"))]
    pub fn item_with_title(&self, title: &str) -> Option<NsMenuItem> {
        let _ = title;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.lastItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lastItem"))]
    pub fn last_item(&self) -> Option<NsMenuItem> {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.select(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "select(_:)"))]
    pub fn select(&self, item: Option<&NsMenuItem>) {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.selectItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectItem(at:)"))]
    pub fn select_item_at(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }
}

impl NsPopUpButton {
    /// `AppKit.NSPopUpButton.selectItem(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectItem(withTitle:)"))]
    pub fn select_item_with_title(&self, title: &str) {
        let _ = title;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.selectItem(withTag:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectItem(withTag:)"))]
    pub fn select_item_with_tag(&self, tag: isize) -> bool {
        let _ = tag;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.setTitle(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setTitle(_:)"))]
    pub fn set_title(&self, string: &str) {
        let _ = string;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.selectedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedItem"))]
    pub fn selected_item(&self) -> Option<NsMenuItem> {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.indexOfSelectedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexOfSelectedItem"))]
    pub fn index_of_selected_item(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.synchronizeTitleAndSelectedItem()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "synchronizeTitleAndSelectedItem()")
    )]
    pub fn synchronize_title_and_selected_item(&self) {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.itemTitle(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "itemTitle(at:)"))]
    pub fn item_title(&self, index: isize) -> String {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.itemTitles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemTitles"))]
    pub fn item_titles(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.titleOfSelectedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleOfSelectedItem"))]
    pub fn title_of_selected_item(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.selectedTag()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectedTag()"))]
    pub fn selected_tag(&self) -> isize {
        match self.absent {}
    }
}
