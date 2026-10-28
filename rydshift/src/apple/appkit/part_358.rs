// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsToolbar {
    /// `AppKit.NSToolbar.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsToolbar {
        main.never()
    }

    /// `AppKit.NSToolbar.insertItem(withItemIdentifier:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertItem(withItemIdentifier:at:)")
    )]
    pub fn insert_item(&self, item_identifier: &NsToolbarItemIdentifier, index: isize) {
        let _ = (item_identifier, index);
        match self.absent {}
    }

    /// `AppKit.NSToolbar.removeItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(at:)"))]
    pub fn remove_item_at(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSToolbar.removeItem(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(identifier:)"))]
    pub fn remove_item_identifier(&self, item_identifier: &NsToolbarItemIdentifier) {
        let _ = item_identifier;
        match self.absent {}
    }

    /// `AppKit.NSToolbar.isVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVisible"))]
    pub fn is_visible(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbar.isVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVisible", set))]
    pub fn set_is_visible(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbar.runCustomizationPalette(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "runCustomizationPalette(_:)"))]
    pub fn run_customization_palette(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSToolbar.customizationPaletteIsRunning`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "customizationPaletteIsRunning")
    )]
    pub fn customization_palette_is_running(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSToolbar.displayMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayMode"))]
    pub fn display_mode(&self) -> NsToolbarDisplayMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbar.displayMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayMode", set))]
    pub fn set_display_mode(&self, value: NsToolbarDisplayMode) {
        let _ = value;
        match self.absent {}
    }
}

impl NsToolbar {
    /// `AppKit.NSToolbar.selectedItemIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedItemIdentifier"))]
    pub fn selected_item_identifier(&self) -> Option<NsToolbarItemIdentifier> {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbar.selectedItemIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectedItemIdentifier", set)
    )]
    pub fn set_selected_item_identifier(&self, value: Option<&NsToolbarItemIdentifier>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbar.allowsUserCustomization`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsUserCustomization"))]
    pub fn allows_user_customization(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbar.allowsUserCustomization`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsUserCustomization", set)
    )]
    pub fn set_allows_user_customization(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbar.allowsDisplayModeCustomization`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDisplayModeCustomization")
    )]
    pub fn allows_display_mode_customization(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbar.allowsDisplayModeCustomization`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDisplayModeCustomization", set)
    )]
    pub fn set_allows_display_mode_customization(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbar.items`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "items"))]
    pub fn items(&self) -> Vec<NsToolbarItem> {
        match self.absent {}
    }

    /// `AppKit.NSToolbar.visibleItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visibleItems"))]
    pub fn visible_items(&self) -> Option<Vec<NsToolbarItem>> {
        match self.absent {}
    }

    /// `AppKit.NSToolbar.itemIdentifiers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemIdentifiers"))]
    pub fn item_identifiers(&self) -> Vec<NsToolbarItemIdentifier> {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbar.itemIdentifiers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemIdentifiers", set))]
    pub fn set_item_identifiers(&self, value: &[&NsToolbarItemIdentifier]) {
        let _ = value;
        match self.absent {}
    }
}

impl NsToolbar {
    /// `AppKit.NSToolbar.autosavesConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autosavesConfiguration"))]
    pub fn autosaves_configuration(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbar.autosavesConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "autosavesConfiguration", set)
    )]
    pub fn set_autosaves_configuration(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbar.validateVisibleItems()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validateVisibleItems()"))]
    pub fn validate_visible_items(&self) {
        match self.absent {}
    }

    /// `AppKit.NSToolbar.allowsExtensionItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsExtensionItems"))]
    pub fn allows_extension_items(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbar.allowsExtensionItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsExtensionItems", set))]
    pub fn set_allows_extension_items(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbar.willAddItemNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willAddItemNotification")
    )]
    pub fn will_add_item_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSToolbar.didRemoveItemNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didRemoveItemNotification")
    )]
    pub fn did_remove_item_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }
}

/// `AppKit.NSToolbar.DisplayMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSToolbar.DisplayMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsToolbarDisplayMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "iconAndLabel"))]
    IconAndLabel,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "iconOnly"))]
    IconOnly,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "labelOnly"))]
    LabelOnly,
}
