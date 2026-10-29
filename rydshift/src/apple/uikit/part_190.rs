// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `UIKit.UIEditMenuConfiguration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiEditMenuConfiguration {
        main.never()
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
    /// `UIKit.UIEditMenuInteraction.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiEditMenuInteractionDelegate> {
        match self.absent {}
    }

    /// `UIKit.UIEditMenuInteraction.init(delegate:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(delegate:)"))]
    pub fn with_delegate(
        main: MainThread,
        delegate: Option<&AnyUiEditMenuInteractionDelegate>,
    ) -> UiEditMenuInteraction {
        let _ = delegate;
        main.never()
    }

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

    /// `UIKit.UIEditMenuInteraction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiEditMenuInteraction {
        main.never()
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
}

impl UiEditMenuInteraction {
    /// `UIKit.UIEditMenuInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

/// `any UIKit.UIEditMenuInteractionAnimating`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIEditMenuInteractionAnimating", main_actor)
)]
pub struct AnyUiEditMenuInteractionAnimating {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiEditMenuInteractionAnimating {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiEditMenuInteractionAnimating {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiEditMenuInteractionAnimating) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UIEditMenuInteractionDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIEditMenuInteractionDelegate")
)]
pub struct AnyUiEditMenuInteractionDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiEditMenuInteractionDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiEditMenuInteractionDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiEditMenuInteractionDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiEditMenuInteractionDelegate {
    /// An object that conforms to `UIKit.UIEditMenuInteractionDelegate` by `value`'s impl of `UiEditMenuInteractionDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiEditMenuInteractionDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiEditMenuInteractionDelegate {
        let _ = value;
        main.never()
    }
}
