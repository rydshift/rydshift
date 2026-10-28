// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMenuProperties {
    /// `AppKit.NSMenu.Properties.propertyItemTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "propertyItemTitle"))]
    pub fn property_item_title(platform: Platform) -> NsMenuProperties {
        platform.never()
    }

    /// `AppKit.NSMenu.Properties.propertyItemAttributedTitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "propertyItemAttributedTitle")
    )]
    pub fn property_item_attributed_title(platform: Platform) -> NsMenuProperties {
        platform.never()
    }

    /// `AppKit.NSMenu.Properties.propertyItemKeyEquivalent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "propertyItemKeyEquivalent")
    )]
    pub fn property_item_key_equivalent(platform: Platform) -> NsMenuProperties {
        platform.never()
    }

    /// `AppKit.NSMenu.Properties.propertyItemImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "propertyItemImage"))]
    pub fn property_item_image(platform: Platform) -> NsMenuProperties {
        platform.never()
    }

    /// `AppKit.NSMenu.Properties.propertyItemEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "propertyItemEnabled")
    )]
    pub fn property_item_enabled(platform: Platform) -> NsMenuProperties {
        platform.never()
    }

    /// `AppKit.NSMenu.Properties.propertyItemAccessibilityDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "propertyItemAccessibilityDescription")
    )]
    pub fn property_item_accessibility_description(platform: Platform) -> NsMenuProperties {
        platform.never()
    }
}

/// `AppKit.NSMenu.SelectionMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSMenu.SelectionMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsMenuSelectionMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "selectOne"))]
    SelectOne,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "selectAny"))]
    SelectAny,
}

/// `AppKit.NSMenuToolbarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSMenuToolbarItem", main_actor)
)]
pub struct NsMenuToolbarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsMenuToolbarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsMenuToolbarItem {
    /// The value as a `AppKit.NSToolbarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_toolbar_item(&self) -> NsToolbarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSMenuToolbarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMenuToolbarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMenuToolbarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMenuToolbarItem {
    /// `AppKit.NSMenuToolbarItem.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu"))]
    pub fn menu(&self) -> NsMenu {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuToolbarItem.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu", set))]
    pub fn set_menu(&self, value: &NsMenu) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuToolbarItem.showsIndicator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsIndicator"))]
    pub fn shows_indicator(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuToolbarItem.showsIndicator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsIndicator", set))]
    pub fn set_shows_indicator(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuToolbarItem.init(itemIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(itemIdentifier:)"))]
    pub fn with_item_identifier(
        main: MainThread,
        item_identifier: &NsToolbarItemIdentifier,
    ) -> NsMenuToolbarItem {
        let _ = item_identifier;
        main.never()
    }

    /// `AppKit.NSMenuToolbarItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsMenuToolbarItem {
        main.never()
    }
}

/// `AppKit.NSMutableFontCollection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSMutableFontCollection")
)]
pub struct NsMutableFontCollection {
    pub(crate) absent: Absent,
}

impl Clone for NsMutableFontCollection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMutableFontCollection {
    /// The value as a `AppKit.NSFontCollection`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_font_collection(&self) -> NsFontCollection {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSMutableFontCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMutableFontCollection> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMutableFontCollection) -> bool {
        let _ = other;
        match self.absent {}
    }
}
