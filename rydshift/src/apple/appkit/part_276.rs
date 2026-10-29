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

/// `any AppKit.NSMenuItemValidation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSMenuItemValidation")
)]
pub struct AnyNsMenuItemValidation {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsMenuItemValidation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsMenuItemValidation {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsMenuItemValidation) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsMenuItemValidation {
    /// An object that conforms to `AppKit.NSMenuItemValidation` by `value`'s impl of `NsMenuItemValidation`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsMenuItemValidation>(main: MainThread, value: T) -> AnyNsMenuItemValidation {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSMenuItemValidation`, which a type conforms to through an adapter: `AnyNsMenuItemValidation::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSMenuItemValidation")
)]
pub trait NsMenuItemValidation: Sized + 'static {
    /// `AppKit.NSMenuItemValidation.validateMenuItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "validateMenuItem(_:)"))]
    fn validate_menu_item(&self, main: MainThread, menu_item: NsMenuItem) -> bool;
}

/// `AppKit.NSMenu.PresentationStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSMenu.PresentationStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsMenuPresentationStyle(pub isize);

impl NsMenuPresentationStyle {
    /// `AppKit.NSMenu.PresentationStyle.regular`.
    pub const REGULAR: NsMenuPresentationStyle = NsMenuPresentationStyle(0);

    /// `AppKit.NSMenu.PresentationStyle.palette`.
    pub const PALETTE: NsMenuPresentationStyle = NsMenuPresentationStyle(1);
}

/// `AppKit.NSMenu.Properties`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSMenu.Properties", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsMenuProperties(pub usize);

impl std::ops::BitOr for NsMenuProperties {
    type Output = NsMenuProperties;

    fn bitor(self, other: NsMenuProperties) -> NsMenuProperties {
        NsMenuProperties(self.0 | other.0)
    }
}

impl NsMenuProperties {
    /// `AppKit.NSMenu.Properties.propertyItemTitle`.
    pub const PROPERTY_ITEM_TITLE: NsMenuProperties = NsMenuProperties(1);

    /// `AppKit.NSMenu.Properties.propertyItemAttributedTitle`.
    pub const PROPERTY_ITEM_ATTRIBUTED_TITLE: NsMenuProperties = NsMenuProperties(2);

    /// `AppKit.NSMenu.Properties.propertyItemKeyEquivalent`.
    pub const PROPERTY_ITEM_KEY_EQUIVALENT: NsMenuProperties = NsMenuProperties(4);

    /// `AppKit.NSMenu.Properties.propertyItemImage`.
    pub const PROPERTY_ITEM_IMAGE: NsMenuProperties = NsMenuProperties(8);

    /// `AppKit.NSMenu.Properties.propertyItemEnabled`.
    pub const PROPERTY_ITEM_ENABLED: NsMenuProperties = NsMenuProperties(16);

    /// `AppKit.NSMenu.Properties.propertyItemAccessibilityDescription`.
    pub const PROPERTY_ITEM_ACCESSIBILITY_DESCRIPTION: NsMenuProperties = NsMenuProperties(32);
}

/// `AppKit.NSMenu.SelectionMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSMenu.SelectionMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsMenuSelectionMode(pub isize);

impl NsMenuSelectionMode {
    /// `AppKit.NSMenu.SelectionMode.automatic`.
    pub const AUTOMATIC: NsMenuSelectionMode = NsMenuSelectionMode(0);

    /// `AppKit.NSMenu.SelectionMode.selectOne`.
    pub const SELECT_ONE: NsMenuSelectionMode = NsMenuSelectionMode(1);

    /// `AppKit.NSMenu.SelectionMode.selectAny`.
    pub const SELECT_ANY: NsMenuSelectionMode = NsMenuSelectionMode(2);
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
