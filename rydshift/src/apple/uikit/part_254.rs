// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiMenu {
    /// `UIKit.UIMenu.init(title:image:identifier:options:children:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(title:image:identifier:options:children:)")
    )]
    pub fn with_title_image_identifier_options_children(
        main: MainThread,
        title: &str,
        image: Option<&UiImage>,
        identifier: Option<&UiMenuIdentifier>,
        options: UiMenuOptions,
        children: &[&UiMenuElement],
    ) -> UiMenu {
        let _ = (title, image, identifier, options, children);
        main.never()
    }

    /// `UIKit.UIMenu.init(title:subtitle:image:identifier:options:children:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(title:subtitle:image:identifier:options:children:)")
    )]
    pub fn with_title_subtitle_image_identifier_options_children(
        main: MainThread,
        title: &str,
        subtitle: Option<&str>,
        image: Option<&UiImage>,
        identifier: Option<&UiMenuIdentifier>,
        options: UiMenuOptions,
        children: &[&UiMenuElement],
    ) -> UiMenu {
        let _ = (title, subtitle, image, identifier, options, children);
        main.never()
    }

    /// `UIKit.UIMenu.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> UiMenuIdentifier {
        match self.absent {}
    }

    /// `UIKit.UIMenu.options`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "options"))]
    pub fn options(&self) -> UiMenuOptions {
        match self.absent {}
    }

    /// `UIKit.UIMenu.preferredElementSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredElementSize"))]
    pub fn preferred_element_size(&self) -> UiMenuElementSize {
        match self.absent {}
    }

    /// Sets `UIKit.UIMenu.preferredElementSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredElementSize", set))]
    pub fn set_preferred_element_size(&self, value: UiMenuElementSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIMenu.children`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "children"))]
    pub fn children(&self) -> Vec<UiMenuElement> {
        match self.absent {}
    }

    /// `UIKit.UIMenu.selectedElements`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedElements"))]
    pub fn selected_elements(&self) -> Vec<UiMenuElement> {
        match self.absent {}
    }

    /// `UIKit.UIMenu.displayPreferences`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayPreferences"))]
    pub fn display_preferences(&self) -> Option<UiMenuDisplayPreferences> {
        match self.absent {}
    }

    /// Sets `UIKit.UIMenu.displayPreferences`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayPreferences", set))]
    pub fn set_display_preferences(&self, value: Option<&UiMenuDisplayPreferences>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiMenu {
    /// `UIKit.UIMenu.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiMenu> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIMenu.replacingChildren(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replacingChildren(_:)"))]
    pub fn replacing_children(&self, new_children: &[&UiMenuElement]) -> UiMenu {
        let _ = new_children;
        match self.absent {}
    }

    /// `UIKit.UIMenu.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiMenu {
        main.never()
    }
}

/// `any UIKit.UIMenuBuilder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIMenuBuilder", main_actor)
)]
pub struct AnyUiMenuBuilder {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiMenuBuilder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiMenuBuilder {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiMenuBuilder) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIMenuDisplayPreferences`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIMenuDisplayPreferences", main_actor)
)]
pub struct UiMenuDisplayPreferences {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiMenuDisplayPreferences {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiMenuDisplayPreferences {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIMenuDisplayPreferences`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiMenuDisplayPreferences> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiMenuDisplayPreferences) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
