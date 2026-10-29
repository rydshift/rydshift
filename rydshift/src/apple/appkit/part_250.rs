// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMenu {
    /// Sets `AppKit.NSMenu.supermenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supermenu", set))]
    pub fn set_supermenu(&self, value: Option<&NsMenu>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenu.insertItem(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertItem(_:at:)"))]
    pub fn insert_item(&self, new_item: &NsMenuItem, index: isize) {
        let _ = (new_item, index);
        match self.absent {}
    }

    /// `AppKit.NSMenu.addItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addItem(_:)"))]
    pub fn add_item(&self, new_item: &NsMenuItem) {
        let _ = new_item;
        match self.absent {}
    }

    /// `AppKit.NSMenu.removeItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(at:)"))]
    pub fn remove_item_at(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSMenu.removeItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(_:)"))]
    pub fn remove_item(&self, item: &NsMenuItem) {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSMenu.setSubmenu(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setSubmenu(_:for:)"))]
    pub fn set_submenu(&self, menu: Option<&NsMenu>, item: &NsMenuItem) {
        let _ = (menu, item);
        match self.absent {}
    }

    /// `AppKit.NSMenu.removeAllItems()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllItems()"))]
    pub fn remove_all_items(&self) {
        match self.absent {}
    }

    /// `AppKit.NSMenu.items`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "items"))]
    pub fn items(&self) -> Vec<NsMenuItem> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenu.items`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "items", set))]
    pub fn set_items(&self, value: &[&NsMenuItem]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenu.numberOfItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfItems"))]
    pub fn number_of_items(&self) -> isize {
        match self.absent {}
    }
}

impl NsMenu {
    /// `AppKit.NSMenu.item(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "item(at:)"))]
    pub fn item_at(&self, index: isize) -> Option<NsMenuItem> {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSMenu.index(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(of:)"))]
    pub fn index_(&self, item: &NsMenuItem) -> isize {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSMenu.indexOfItem(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexOfItem(withTitle:)"))]
    pub fn index_of_item_with_title(&self, title: &str) -> isize {
        let _ = title;
        match self.absent {}
    }

    /// `AppKit.NSMenu.indexOfItem(withTag:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexOfItem(withTag:)"))]
    pub fn index_of_item_with_tag(&self, tag: isize) -> isize {
        let _ = tag;
        match self.absent {}
    }

    /// `AppKit.NSMenu.indexOfItem(withRepresentedObject:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexOfItem(withRepresentedObject:)")
    )]
    pub fn index_of_item_with_represented_object(&self, object: Option<&NsObject>) -> isize {
        let _ = object;
        match self.absent {}
    }

    /// `AppKit.NSMenu.indexOfItem(withSubmenu:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexOfItem(withSubmenu:)"))]
    pub fn index_of_item_with_submenu(&self, submenu: Option<&NsMenu>) -> isize {
        let _ = submenu;
        match self.absent {}
    }

    /// `AppKit.NSMenu.item(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "item(withTitle:)"))]
    pub fn item_with_title(&self, title: &str) -> Option<NsMenuItem> {
        let _ = title;
        match self.absent {}
    }

    /// `AppKit.NSMenu.item(withTag:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "item(withTag:)"))]
    pub fn item_with_tag(&self, tag: isize) -> Option<NsMenuItem> {
        let _ = tag;
        match self.absent {}
    }

    /// `AppKit.NSMenu.autoenablesItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autoenablesItems"))]
    pub fn autoenables_items(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenu.autoenablesItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autoenablesItems", set))]
    pub fn set_autoenables_items(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsMenu {
    /// `AppKit.NSMenu.update()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "update()"))]
    pub fn update(&self) {
        match self.absent {}
    }

    /// `AppKit.NSMenu.performKeyEquivalent(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performKeyEquivalent(with:)"))]
    pub fn perform_key_equivalent(&self, event: &NsEvent) -> bool {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSMenu.itemChanged(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "itemChanged(_:)"))]
    pub fn item_changed(&self, item: &NsMenuItem) {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSMenu.performActionForItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performActionForItem(at:)"))]
    pub fn perform_action_for_item(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSMenu.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsMenuDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenu.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsMenuDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenu.menuBarHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menuBarHeight"))]
    pub fn menu_bar_height(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSMenu.cancelTracking()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancelTracking()"))]
    pub fn cancel_tracking(&self) {
        match self.absent {}
    }

    /// `AppKit.NSMenu.cancelTrackingWithoutAnimation()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "cancelTrackingWithoutAnimation()")
    )]
    pub fn cancel_tracking_without_animation(&self) {
        match self.absent {}
    }

    /// `AppKit.NSMenu.highlightedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "highlightedItem"))]
    pub fn highlighted_item(&self) -> Option<NsMenuItem> {
        match self.absent {}
    }
}
