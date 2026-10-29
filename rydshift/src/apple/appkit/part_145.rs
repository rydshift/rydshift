// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `AppKit.NSComboBox.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsComboBoxDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBox.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsComboBoxDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.dataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataSource"))]
    pub fn data_source(&self) -> Option<AnyNsComboBoxDataSource> {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBox.dataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataSource", set))]
    pub fn set_data_source(&self, value: Option<&AnyNsComboBoxDataSource>) {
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
}

impl NsComboBox {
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

    /// `AppKit.NSComboBox.willPopUpNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willPopUpNotification")
    )]
    pub fn will_pop_up_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSComboBox.willDismissNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willDismissNotification")
    )]
    pub fn will_dismiss_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSComboBox.selectionDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectionDidChangeNotification")
    )]
    pub fn selection_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSComboBox.selectionIsChangingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectionIsChangingNotification")
    )]
    pub fn selection_is_changing_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSComboBox.init(labelWithString:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(labelWithString:)"))]
    pub fn with_label_with_string(main: MainThread, string_value: &str) -> NsComboBox {
        let _ = string_value;
        main.never()
    }

    /// `AppKit.NSComboBox.init(wrappingLabelWithString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(wrappingLabelWithString:)")
    )]
    pub fn with_wrapping_label_with_string(main: MainThread, string_value: &str) -> NsComboBox {
        let _ = string_value;
        main.never()
    }
}
