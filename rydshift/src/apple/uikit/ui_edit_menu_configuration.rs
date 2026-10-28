// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIEditMenuConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIEditMenuConfiguration", main_actor)
)]
pub struct UiEditMenuConfiguration {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiEditMenuConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiEditMenuConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIEditMenuConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiEditMenuConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiEditMenuConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiEditMenuConfiguration {
    /// `UIKit.UIEditMenuConfiguration.sourcePoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourcePoint"))]
    pub fn source_point(&self) -> CgPoint {
        match self.absent {}
    }

    /// `UIKit.UIEditMenuConfiguration.preferredArrowDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredArrowDirection"))]
    pub fn preferred_arrow_direction(&self) -> UiEditMenuArrowDirection {
        match self.absent {}
    }

    /// Sets `UIKit.UIEditMenuConfiguration.preferredArrowDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredArrowDirection", set)
    )]
    pub fn set_preferred_arrow_direction(&self, value: UiEditMenuArrowDirection) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UIEditMenuInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIEditMenuInteraction", main_actor)
)]
pub struct UiEditMenuInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiEditMenuInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiEditMenuInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIEditMenuInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiEditMenuInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiEditMenuInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiEditMenuInteraction {
    /// `UIKit.UIEditMenuInteraction.presentEditMenu(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "presentEditMenu(with:)"))]
    pub fn present_edit_menu(&self, configuration: &UiEditMenuConfiguration) {
        let _ = configuration;
        match self.absent {}
    }

    /// `UIKit.UIEditMenuInteraction.dismissMenu()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dismissMenu()"))]
    pub fn dismiss_menu(&self) {
        match self.absent {}
    }

    /// `UIKit.UIEditMenuInteraction.reloadVisibleMenu()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadVisibleMenu()"))]
    pub fn reload_visible_menu(&self) {
        match self.absent {}
    }

    /// `UIKit.UIEditMenuInteraction.updateVisibleMenuPosition(animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateVisibleMenuPosition(animated:)")
    )]
    pub fn update_visible_menu_position(&self, animated: bool) {
        let _ = animated;
        match self.absent {}
    }

    /// `UIKit.UIEditMenuInteraction.location(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "location(in:)"))]
    pub fn location(&self, view: Option<&UiView>) -> CgPoint {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIEditMenuInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIEditMenuInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIEditMenuInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

/// `UIKit.UIEditingInteractionConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIEditingInteractionConfiguration")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiEditingInteractionConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
}

/// `UIKit.UIEvent`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIEvent", main_actor))]
pub struct UiEvent {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiEvent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiEvent {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIEvent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiEvent> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiEvent) -> bool {
        let _ = other;
        match self.absent {}
    }
}
