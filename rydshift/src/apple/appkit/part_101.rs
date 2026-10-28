// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsComboBox {
    /// `AppKit.NSComboBox.hasVerticalScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasVerticalScroller"))]
    pub fn has_vertical_scroller(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBox.hasVerticalScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasVerticalScroller", set))]
    pub fn set_has_vertical_scroller(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.intercellSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intercellSpacing"))]
    pub fn intercell_spacing(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBox.intercellSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intercellSpacing", set))]
    pub fn set_intercell_spacing(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.itemHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemHeight"))]
    pub fn item_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBox.itemHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemHeight", set))]
    pub fn set_item_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.numberOfVisibleItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfVisibleItems"))]
    pub fn number_of_visible_items(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBox.numberOfVisibleItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfVisibleItems", set))]
    pub fn set_number_of_visible_items(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.isButtonBordered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isButtonBordered"))]
    pub fn is_button_bordered(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBox.isButtonBordered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isButtonBordered", set))]
    pub fn set_is_button_bordered(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsComboBox {
    /// `AppKit.NSComboBox.reloadData()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadData()"))]
    pub fn reload_data(&self) {
        match self.absent {}
    }

    /// `AppKit.NSComboBox.noteNumberOfItemsChanged()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "noteNumberOfItemsChanged()"))]
    pub fn note_number_of_items_changed(&self) {
        match self.absent {}
    }

    /// `AppKit.NSComboBox.usesDataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesDataSource"))]
    pub fn uses_data_source(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBox.usesDataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesDataSource", set))]
    pub fn set_uses_data_source(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.scrollItemAtIndexToTop(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollItemAtIndexToTop(_:)"))]
    pub fn scroll_item_at_index_to_top(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.scrollItemAtIndexToVisible(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollItemAtIndexToVisible(_:)")
    )]
    pub fn scroll_item_at_index_to_visible(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.selectItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectItem(at:)"))]
    pub fn select_item_at(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.deselectItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deselectItem(at:)"))]
    pub fn deselect_item(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.indexOfSelectedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexOfSelectedItem"))]
    pub fn index_of_selected_item(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSComboBox.numberOfItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfItems"))]
    pub fn number_of_items(&self) -> isize {
        match self.absent {}
    }
}

impl NsComboBox {
    /// `AppKit.NSComboBox.completes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "completes"))]
    pub fn completes(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBox.completes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "completes", set))]
    pub fn set_completes(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.addItem(withObjectValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addItem(withObjectValue:)"))]
    pub fn add_item(&self, object: &NsObject) {
        let _ = object;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.addItems(withObjectValues:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addItems(withObjectValues:)"))]
    pub fn add_items(&self, objects: &[&NsObject]) {
        let _ = objects;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.insertItem(withObjectValue:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertItem(withObjectValue:at:)")
    )]
    pub fn insert_item(&self, object: &NsObject, index: isize) {
        let _ = (object, index);
        match self.absent {}
    }

    /// `AppKit.NSComboBox.removeItem(withObjectValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeItem(withObjectValue:)")
    )]
    pub fn remove_item_with_object_value(&self, object: &NsObject) {
        let _ = object;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.removeItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(at:)"))]
    pub fn remove_item_at(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.removeAllItems()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllItems()"))]
    pub fn remove_all_items(&self) {
        match self.absent {}
    }

    /// `AppKit.NSComboBox.selectItem(withObjectValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "selectItem(withObjectValue:)")
    )]
    pub fn select_item_with_object_value(&self, object: Option<&NsObject>) {
        let _ = object;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.indexOfItem(withObjectValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexOfItem(withObjectValue:)")
    )]
    pub fn index_of_item(&self, object: &NsObject) -> isize {
        let _ = object;
        match self.absent {}
    }
}
