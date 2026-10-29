// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIListContentConfiguration.TextProperties.TextAlignment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIListContentConfiguration.TextProperties.TextAlignment")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiListContentConfigurationTextPropertiesTextAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "natural"))]
    Natural,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "center"))]
    Center,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "justified"))]
    Justified,
}

/// `UIKit.UIListContentConfiguration.TextProperties.TextTransform`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIListContentConfiguration.TextProperties.TextTransform")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiListContentConfigurationTextPropertiesTextTransform {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "uppercase"))]
    Uppercase,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lowercase"))]
    Lowercase,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "capitalized"))]
    Capitalized,
}

/// `UIKit.UIListContentView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIListContentView", main_actor)
)]
pub struct UiListContentView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiListContentView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiListContentView {
    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIListContentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiListContentView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiListContentView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiListContentView {
    /// `UIKit.UIListContentView.supports(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "supports(_:)"))]
    pub fn supports(&self, configuration: &AnyUiContentConfiguration) -> bool {
        let _ = configuration;
        match self.absent {}
    }

    /// `UIKit.UIListContentView.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration"))]
    pub fn configuration(&self) -> AnyUiContentConfiguration {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentView.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration", set))]
    pub fn set_configuration(&self, value: &AnyUiContentConfiguration) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentView.init(configuration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(configuration:)"))]
    pub fn with_configuration(
        main: MainThread,
        configuration: &UiListContentConfiguration,
    ) -> UiListContentView {
        let _ = configuration;
        main.never()
    }

    /// `UIKit.UIListContentView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiListContentView> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIListContentView.textLayoutGuide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLayoutGuide"))]
    pub fn text_layout_guide(&self) -> Option<UiLayoutGuide> {
        match self.absent {}
    }

    /// `UIKit.UIListContentView.secondaryTextLayoutGuide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secondaryTextLayoutGuide"))]
    pub fn secondary_text_layout_guide(&self) -> Option<UiLayoutGuide> {
        match self.absent {}
    }

    /// `UIKit.UIListContentView.imageLayoutGuide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageLayoutGuide"))]
    pub fn image_layout_guide(&self) -> Option<UiLayoutGuide> {
        match self.absent {}
    }
}

/// `UIKit.UIListEnvironment`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIListEnvironment"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiListEnvironment(pub isize);

impl UiListEnvironment {
    /// `UIKit.UIListEnvironment.unspecified`.
    pub const UNSPECIFIED: UiListEnvironment = UiListEnvironment(0);

    /// `UIKit.UIListEnvironment.none`.
    pub const NONE: UiListEnvironment = UiListEnvironment(1);

    /// `UIKit.UIListEnvironment.plain`.
    pub const PLAIN: UiListEnvironment = UiListEnvironment(2);

    /// `UIKit.UIListEnvironment.grouped`.
    pub const GROUPED: UiListEnvironment = UiListEnvironment(3);

    /// `UIKit.UIListEnvironment.insetGrouped`.
    pub const INSET_GROUPED: UiListEnvironment = UiListEnvironment(4);

    /// `UIKit.UIListEnvironment.sidebar`.
    pub const SIDEBAR: UiListEnvironment = UiListEnvironment(5);

    /// `UIKit.UIListEnvironment.sidebarPlain`.
    pub const SIDEBAR_PLAIN: UiListEnvironment = UiListEnvironment(6);
}

/// `UIKit.UIListSeparatorConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIListSeparatorConfiguration")
)]
pub struct UiListSeparatorConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for UiListSeparatorConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
