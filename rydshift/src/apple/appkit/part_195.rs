// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `AppKit.NSMenu.minimumWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumWidth"))]
    pub fn minimum_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenu.minimumWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumWidth", set))]
    pub fn set_minimum_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl NsMenu {
    /// `AppKit.NSMenu.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size"))]
    pub fn size(&self) -> CgSize {
        match self.absent {}
    }

    /// `AppKit.NSMenu.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font"))]
    pub fn font(&self) -> Option<NsFont> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenu.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font", set))]
    pub fn set_font(&self, value: Option<&NsFont>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenu.allowsContextMenuPlugIns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsContextMenuPlugIns"))]
    pub fn allows_context_menu_plug_ins(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenu.allowsContextMenuPlugIns`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsContextMenuPlugIns", set)
    )]
    pub fn set_allows_context_menu_plug_ins(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenu.automaticallyInsertsWritingToolsItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "automaticallyInsertsWritingToolsItems",
            available = "macOS 15.2"
        )
    )]
    pub fn automatically_inserts_writing_tools_items(&self, since: SinceMacos15_2) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `AppKit.NSMenu.automaticallyInsertsWritingToolsItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "automaticallyInsertsWritingToolsItems",
            set,
            available = "macOS 15.2"
        )
    )]
    pub fn set_automatically_inserts_writing_tools_items(
        &self,
        since: SinceMacos15_2,
        value: bool,
    ) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `AppKit.NSMenu.showsStateColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsStateColumn"))]
    pub fn shows_state_column(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenu.showsStateColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsStateColumn", set))]
    pub fn set_shows_state_column(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenu.userInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "userInterfaceLayoutDirection")
    )]
    pub fn user_interface_layout_direction(&self) -> NsUserInterfaceLayoutDirection {
        match self.absent {}
    }
}
