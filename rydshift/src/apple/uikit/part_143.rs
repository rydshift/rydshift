// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiEdgeInsets {
    /// `UIKit.UIEdgeInsets.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiEdgeInsets {
        platform.never()
    }

    /// `UIKit.UIEdgeInsets.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "top"))]
    pub fn top(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIEdgeInsets.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "top", set))]
    pub fn set_top(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIEdgeInsets.left`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "left"))]
    pub fn left(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIEdgeInsets.left`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "left", set))]
    pub fn set_left(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIEdgeInsets.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottom"))]
    pub fn bottom(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIEdgeInsets.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottom", set))]
    pub fn set_bottom(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIEdgeInsets.right`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "right"))]
    pub fn right(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIEdgeInsets.right`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "right", set))]
    pub fn set_right(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIEdgeInsets.zero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zero"))]
    pub fn zero(platform: Platform) -> UiEdgeInsets {
        platform.never()
    }
}

/// `UIKit.UIEditMenuArrowDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIEditMenuArrowDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiEditMenuArrowDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "up"))]
    Up,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "down"))]
    Down,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "right"))]
    Right,
}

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
}
