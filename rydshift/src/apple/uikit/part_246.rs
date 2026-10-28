// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiMenuDisplayPreferences {
    /// `UIKit.UIMenuDisplayPreferences.maximumNumberOfTitleLines`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumNumberOfTitleLines"))]
    pub fn maximum_number_of_title_lines(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UIMenuDisplayPreferences.maximumNumberOfTitleLines`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumNumberOfTitleLines", set)
    )]
    pub fn set_maximum_number_of_title_lines(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIMenuDisplayPreferences.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiMenuDisplayPreferences> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIMenuDisplayPreferences.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiMenuDisplayPreferences {
        main.never()
    }

    /// `UIKit.UIMenuDisplayPreferences.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIMenuDisplayPreferences.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(main: MainThread) -> bool {
        main.never()
    }
}

/// `UIKit.UIMenuElement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIMenuElement", main_actor)
)]
pub struct UiMenuElement {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiMenuElement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiMenuElement {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIMenuElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiMenuElement> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiMenuElement) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
