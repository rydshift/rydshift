// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiMenuElement {
    /// `UIKit.UIMenuElement.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIMenuElement.subtitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subtitle"))]
    pub fn subtitle(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIMenuElement.subtitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subtitle", set))]
    pub fn set_subtitle(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIMenuElement.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// `UIKit.UIMenuElement.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiMenuElement> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIMenuElement.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiMenuElement {
        main.never()
    }

    /// `UIKit.UIMenuElement.accessibilityIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityIdentifier"))]
    pub fn accessibility_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIMenuElement.accessibilityIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityIdentifier", set)
    )]
    pub fn set_accessibility_identifier(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIMenuElement.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIMenuElement.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(main: MainThread) -> bool {
        main.never()
    }
}

/// `UIKit.UIMenuElement.Attributes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIMenuElement.Attributes", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiMenuElementAttributes(pub usize);

impl std::ops::BitOr for UiMenuElementAttributes {
    type Output = UiMenuElementAttributes;

    fn bitor(self, other: UiMenuElementAttributes) -> UiMenuElementAttributes {
        UiMenuElementAttributes(self.0 | other.0)
    }
}

impl UiMenuElementAttributes {
    /// `UIKit.UIMenuElement.Attributes.disabled`.
    pub const DISABLED: UiMenuElementAttributes = UiMenuElementAttributes(1);

    /// `UIKit.UIMenuElement.Attributes.destructive`.
    pub const DESTRUCTIVE: UiMenuElementAttributes = UiMenuElementAttributes(2);

    /// `UIKit.UIMenuElement.Attributes.hidden`.
    pub const HIDDEN: UiMenuElementAttributes = UiMenuElementAttributes(4);

    /// `UIKit.UIMenuElement.Attributes.keepsMenuPresented`.
    pub const KEEPS_MENU_PRESENTED: UiMenuElementAttributes = UiMenuElementAttributes(8);
}

/// `UIKit.UIMenu.ElementSize`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIMenu.ElementSize"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiMenuElementSize(pub isize);

impl UiMenuElementSize {
    /// `UIKit.UIMenu.ElementSize.small`.
    pub const SMALL: UiMenuElementSize = UiMenuElementSize(0);

    /// `UIKit.UIMenu.ElementSize.medium`.
    pub const MEDIUM: UiMenuElementSize = UiMenuElementSize(1);

    /// `UIKit.UIMenu.ElementSize.large`.
    pub const LARGE: UiMenuElementSize = UiMenuElementSize(2);

    /// `UIKit.UIMenu.ElementSize.automatic`.
    pub const AUTOMATIC: UiMenuElementSize = UiMenuElementSize(-1);
}

/// `UIKit.UIMenuElement.State`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIMenuElement.State"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiMenuElementState(pub isize);

impl UiMenuElementState {
    /// `UIKit.UIMenuElement.State.off`.
    pub const OFF: UiMenuElementState = UiMenuElementState(0);

    /// `UIKit.UIMenuElement.State.on`.
    pub const ON: UiMenuElementState = UiMenuElementState(1);

    /// `UIKit.UIMenuElement.State.mixed`.
    pub const MIXED: UiMenuElementState = UiMenuElementState(2);
}

/// `UIKit.UIMenu.Identifier`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIMenu.Identifier"))]
pub struct UiMenuIdentifier {
    pub(crate) absent: Absent,
}

impl Clone for UiMenuIdentifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiMenuIdentifier {
    /// `UIKit.UIMenu.Identifier.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: &str) -> UiMenuIdentifier {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> UiMenuIdentifier {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.application`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "application", main_actor)
    )]
    pub fn application(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.file`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "file", main_actor))]
    pub fn file(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.edit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "edit", main_actor))]
    pub fn edit(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "view", main_actor))]
    pub fn view(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.window`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "window", main_actor))]
    pub fn window(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.help`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "help", main_actor))]
    pub fn help(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.about`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "about", main_actor))]
    pub fn about(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.preferences`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "preferences", main_actor)
    )]
    pub fn preferences(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }
}
