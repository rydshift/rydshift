// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSMenuDelegate`, which a type conforms to through an adapter: `AnyNsMenuDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSMenuDelegate"))]
pub trait NsMenuDelegate: Sized + 'static {
    /// `AppKit.NSMenuDelegate.confinementRect(for:on:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "confinementRect(for:on:)")
    )]
    fn confinement_rect(&self, main: MainThread, menu: NsMenu, screen: Option<NsScreen>) -> CgRect {
        let _ = (menu, screen);
        main.never()
    }

    /// `AppKit.NSMenuDelegate.menuDidClose(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "menuDidClose(_:)"))]
    fn menu_did_close(&self, main: MainThread, menu: NsMenu) {
        let _ = menu;
        main.never()
    }

    /// `AppKit.NSMenuDelegate.menuNeedsUpdate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "menuNeedsUpdate(_:)"))]
    fn menu_needs_update(&self, main: MainThread, menu: NsMenu) {
        let _ = menu;
        main.never()
    }

    /// `AppKit.NSMenuDelegate.menu(_:update:at:shouldCancel:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "menu(_:update:at:shouldCancel:)")
    )]
    fn menu_update_at_should_cancel(
        &self,
        main: MainThread,
        menu: NsMenu,
        item: NsMenuItem,
        index: isize,
        should_cancel: bool,
    ) -> bool {
        let _ = (menu, item, index, should_cancel);
        main.never()
    }

    /// `AppKit.NSMenuDelegate.menu(_:willHighlight:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "menu(_:willHighlight:)"))]
    fn menu_will_highlight(&self, main: MainThread, menu: NsMenu, item: Option<NsMenuItem>) {
        let _ = (menu, item);
        main.never()
    }

    /// `AppKit.NSMenuDelegate.menuWillOpen(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "menuWillOpen(_:)"))]
    fn menu_will_open(&self, main: MainThread, menu: NsMenu) {
        let _ = menu;
        main.never()
    }

    /// `AppKit.NSMenuDelegate.numberOfItems(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "numberOfItems(in:)"))]
    fn number_of_items(&self, main: MainThread, menu: NsMenu) -> isize {
        let _ = menu;
        main.never()
    }
}

/// `AppKit.NSMenuItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSMenuItem"))]
pub struct NsMenuItem {
    pub(crate) absent: Absent,
}

impl Clone for NsMenuItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMenuItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSMenuItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMenuItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMenuItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMenuItem {
    /// `AppKit.NSMenuItem.sectionHeader(title:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "sectionHeader(title:)")
    )]
    pub fn section_header(platform: Platform, title: &str) -> NsMenuItem {
        let _ = title;
        platform.never()
    }

    /// `AppKit.NSMenuItem.usesUserKeyEquivalents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "usesUserKeyEquivalents")
    )]
    pub fn uses_user_key_equivalents(platform: Platform) -> bool {
        platform.never()
    }

    /// Sets `AppKit.NSMenuItem.usesUserKeyEquivalents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "usesUserKeyEquivalents", set)
    )]
    pub fn set_uses_user_key_equivalents(platform: Platform, value: bool) {
        let _ = value;
        platform.never()
    }

    /// `AppKit.NSMenuItem.separator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "separator()"))]
    pub fn separator(platform: Platform) -> NsMenuItem {
        platform.never()
    }

    /// `AppKit.NSMenuItem.writingToolsItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "writingToolsItems", available = "macOS 15.2")
    )]
    pub fn writing_tools_items(platform: Platform, since: SinceMacos15_2) -> Vec<NsMenuItem> {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSMenuItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> NsMenuItem {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSMenuItem.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu"))]
    pub fn menu(&self) -> Option<NsMenu> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItem.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu", set))]
    pub fn set_menu(&self, value: Option<&NsMenu>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.hasSubmenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasSubmenu"))]
    pub fn has_submenu(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.submenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "submenu"))]
    pub fn submenu(&self) -> Option<NsMenu> {
        match self.absent {}
    }
}
