// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSToolbar`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSToolbar", main_actor))]
pub struct NsToolbar {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsToolbar {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsToolbar {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSToolbar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsToolbar> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsToolbar) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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

    /// `AppKit.NSToolbar.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsToolbarDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbar.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsToolbarDelegate>) {
        let _ = value;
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
}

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
