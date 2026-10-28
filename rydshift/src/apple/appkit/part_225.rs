// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPopUpButtonCell {
    /// `AppKit.NSPopUpButtonCell.altersStateOfSelectedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "altersStateOfSelectedItem"))]
    pub fn alters_state_of_selected_item(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopUpButtonCell.altersStateOfSelectedItem`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "altersStateOfSelectedItem", set)
    )]
    pub fn set_alters_state_of_selected_item(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.addItem(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addItem(withTitle:)"))]
    pub fn add_item(&self, title: &str) {
        let _ = title;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.addItems(withTitles:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addItems(withTitles:)"))]
    pub fn add_items(&self, item_titles: &[&str]) {
        let _ = item_titles;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.insertItem(withTitle:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertItem(withTitle:at:)"))]
    pub fn insert_item(&self, title: &str, index: isize) {
        let _ = (title, index);
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.removeItem(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(withTitle:)"))]
    pub fn remove_item_with_title(&self, title: &str) {
        let _ = title;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.removeItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(at:)"))]
    pub fn remove_item_at(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.removeAllItems()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllItems()"))]
    pub fn remove_all_items(&self) {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.itemArray`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemArray"))]
    pub fn item_array(&self) -> Vec<NsMenuItem> {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.numberOfItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfItems"))]
    pub fn number_of_items(&self) -> isize {
        match self.absent {}
    }
}

impl NsPopUpButtonCell {
    /// `AppKit.NSPopUpButtonCell.index(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(of:)"))]
    pub fn index_(&self, item: &NsMenuItem) -> isize {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.indexOfItem(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexOfItem(withTitle:)"))]
    pub fn index_of_item_with_title(&self, title: &str) -> isize {
        let _ = title;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.indexOfItem(withTag:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexOfItem(withTag:)"))]
    pub fn index_of_item_with_tag(&self, tag: isize) -> isize {
        let _ = tag;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.indexOfItem(withRepresentedObject:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexOfItem(withRepresentedObject:)")
    )]
    pub fn index_of_item_with_represented_object(&self, obj: Option<&NsObject>) -> isize {
        let _ = obj;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.item(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "item(at:)"))]
    pub fn item_at(&self, index: isize) -> Option<NsMenuItem> {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.item(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "item(withTitle:)"))]
    pub fn item_with_title(&self, title: &str) -> Option<NsMenuItem> {
        let _ = title;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.lastItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lastItem"))]
    pub fn last_item(&self) -> Option<NsMenuItem> {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.select(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "select(_:)"))]
    pub fn select(&self, item: Option<&NsMenuItem>) {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.selectItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectItem(at:)"))]
    pub fn select_item_at(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.selectItem(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectItem(withTitle:)"))]
    pub fn select_item_with_title(&self, title: &str) {
        let _ = title;
        match self.absent {}
    }
}

impl NsPopUpButtonCell {
    /// `AppKit.NSPopUpButtonCell.selectItem(withTag:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectItem(withTag:)"))]
    pub fn select_item_with_tag(&self, tag: isize) -> bool {
        let _ = tag;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.setTitle(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setTitle(_:)"))]
    pub fn set_title(&self, string: Option<&str>) {
        let _ = string;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.selectedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedItem"))]
    pub fn selected_item(&self) -> Option<NsMenuItem> {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.indexOfSelectedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexOfSelectedItem"))]
    pub fn index_of_selected_item(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.synchronizeTitleAndSelectedItem()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "synchronizeTitleAndSelectedItem()")
    )]
    pub fn synchronize_title_and_selected_item(&self) {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.itemTitle(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "itemTitle(at:)"))]
    pub fn item_title(&self, index: isize) -> String {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.itemTitles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemTitles"))]
    pub fn item_titles(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.titleOfSelectedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleOfSelectedItem"))]
    pub fn title_of_selected_item(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.attachPopUp(withFrame:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "attachPopUp(withFrame:in:)"))]
    pub fn attach_pop_up(&self, cell_frame: CgRect, control_view: &NsView) {
        let _ = (cell_frame, control_view);
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.dismissPopUp()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dismissPopUp()"))]
    pub fn dismiss_pop_up(&self) {
        match self.absent {}
    }
}
