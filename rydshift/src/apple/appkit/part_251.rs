// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMenuItemCell {
    /// `AppKit.NSMenuItemCell.drawKeyEquivalent(withFrame:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawKeyEquivalent(withFrame:in:)")
    )]
    pub fn draw_key_equivalent(&self, cell_frame: CgRect, control_view: &NsView) {
        let _ = (cell_frame, control_view);
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.drawBorderAndBackground(withFrame:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawBorderAndBackground(withFrame:in:)")
    )]
    pub fn draw_border_and_background(&self, cell_frame: CgRect, control_view: &NsView) {
        let _ = (cell_frame, control_view);
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.tag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tag"))]
    pub fn tag(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItemCell.tag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tag", set))]
    pub fn set_tag(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.init(imageCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(imageCell:)"))]
    pub fn with_image_cell(main: MainThread, image: Option<&NsImage>) -> NsMenuItemCell {
        let _ = image;
        main.never()
    }

    /// `AppKit.NSMenuItemCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsMenuItemCell {
        main.never()
    }
}

/// `AppKit.NSMenu.PresentationStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSMenu.PresentationStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsMenuPresentationStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "regular"))]
    Regular,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "palette"))]
    Palette,
}

/// `AppKit.NSMenu.Properties`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSMenu.Properties"))]
pub struct NsMenuProperties {
    pub(crate) absent: Absent,
}

impl Clone for NsMenuProperties {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
