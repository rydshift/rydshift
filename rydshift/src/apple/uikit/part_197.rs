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
}

/// `UIKit.UIMenuElement.Attributes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIMenuElement.Attributes")
)]
pub struct UiMenuElementAttributes {
    pub(crate) absent: Absent,
}

impl Clone for UiMenuElementAttributes {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiMenuElementAttributes {
    /// `UIKit.UIMenuElement.Attributes.disabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "disabled", main_actor)
    )]
    pub fn disabled(main: MainThread) -> UiMenuElementAttributes {
        main.never()
    }

    /// `UIKit.UIMenuElement.Attributes.destructive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "destructive", main_actor)
    )]
    pub fn destructive(main: MainThread) -> UiMenuElementAttributes {
        main.never()
    }

    /// `UIKit.UIMenuElement.Attributes.hidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hidden", main_actor))]
    pub fn hidden(main: MainThread) -> UiMenuElementAttributes {
        main.never()
    }

    /// `UIKit.UIMenuElement.Attributes.keepsMenuPresented`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keepsMenuPresented", main_actor)
    )]
    pub fn keeps_menu_presented(main: MainThread) -> UiMenuElementAttributes {
        main.never()
    }
}

/// `UIKit.UIMenu.ElementSize`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIMenu.ElementSize"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiMenuElementSize {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "small"))]
    Small,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "large"))]
    Large,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
}

/// `UIKit.UIMenuElement.State`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIMenuElement.State"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiMenuElementState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "off"))]
    Off,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "on"))]
    On,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "mixed"))]
    Mixed,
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
