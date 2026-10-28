// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsMenuItem {
    /// Sets `AppKit.NSMenuItem.submenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "submenu", set))]
    pub fn set_submenu(&self, value: Option<&NsMenu>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.parent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parent"))]
    pub fn parent(&self) -> Option<NsMenuItem> {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItem.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle"))]
    pub fn attributed_title(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItem.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle", set))]
    pub fn set_attributed_title(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.subtitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subtitle"))]
    pub fn subtitle(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItem.subtitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subtitle", set))]
    pub fn set_subtitle(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.isSeparatorItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSeparatorItem"))]
    pub fn is_separator_item(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.isSectionHeader`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSectionHeader"))]
    pub fn is_section_header(&self) -> bool {
        match self.absent {}
    }
}
