// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsToolbar {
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
}

impl NsToolbar {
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

/// `any AppKit.NSToolbarDelegate`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSToolbarDelegate"))]
pub struct AnyNsToolbarDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsToolbarDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsToolbarDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsToolbarDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsToolbarDelegate {
    /// An object that conforms to `AppKit.NSToolbarDelegate` by `value`'s impl of `NsToolbarDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsToolbarDelegate>(main: MainThread, value: T) -> AnyNsToolbarDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSToolbarDelegate`, which a type conforms to through an adapter: `AnyNsToolbarDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSToolbarDelegate"))]
pub trait NsToolbarDelegate: Sized + 'static {
    optional_requirement!("toolbarAllowedItemIdentifiers(_:)" fn toolbar_allowed_item_identifiers(&self, main: MainThread, toolbar: NsToolbar) -> Vec<NsToolbarItemIdentifier>);
    optional_requirement!("toolbarDefaultItemIdentifiers(_:)" fn toolbar_default_item_identifiers(&self, main: MainThread, toolbar: NsToolbar) -> Vec<NsToolbarItemIdentifier>);
    optional_requirement!("toolbarDidRemoveItem(_:)" fn toolbar_did_remove_item(&self, main: MainThread, notification: Notification));
    optional_requirement!("toolbar(_:itemForItemIdentifier:willBeInsertedIntoToolbar:)" fn toolbar_item_for_item_identifier_will_be_inserted_into_toolbar(&self, main: MainThread, toolbar: NsToolbar, item_identifier: NsToolbarItemIdentifier, flag: bool) -> Option<NsToolbarItem>);
    optional_requirement!("toolbar(_:itemIdentifier:canBeInsertedAt:)" fn toolbar_item_identifier_can_be_inserted_at(&self, main: MainThread, toolbar: NsToolbar, item_identifier: NsToolbarItemIdentifier, index: isize) -> bool);
    optional_requirement!("toolbarSelectableItemIdentifiers(_:)" fn toolbar_selectable_item_identifiers(&self, main: MainThread, toolbar: NsToolbar) -> Vec<NsToolbarItemIdentifier>);
    optional_requirement!("toolbarWillAddItem(_:)" fn toolbar_will_add_item(&self, main: MainThread, notification: Notification));
}

/// `AppKit.NSToolbar.DisplayMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSToolbar.DisplayMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsToolbarDisplayMode(pub usize);
