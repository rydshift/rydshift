// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIContextMenuConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIContextMenuConfiguration", main_actor)
)]
pub struct UiContextMenuConfiguration {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiContextMenuConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiContextMenuConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIContextMenuConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiContextMenuConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiContextMenuConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiContextMenuConfiguration {
    /// `UIKit.UIContextMenuConfiguration.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> AnyNsCopying {
        match self.absent {}
    }

    /// `UIKit.UIContextMenuConfiguration.badgeCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "badgeCount"))]
    pub fn badge_count(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UIContextMenuConfiguration.badgeCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "badgeCount", set))]
    pub fn set_badge_count(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContextMenuConfiguration.preferredMenuElementOrder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredMenuElementOrder"))]
    pub fn preferred_menu_element_order(&self) -> UiContextMenuConfigurationElementOrder {
        match self.absent {}
    }

    /// Sets `UIKit.UIContextMenuConfiguration.preferredMenuElementOrder`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredMenuElementOrder", set)
    )]
    pub fn set_preferred_menu_element_order(&self, value: UiContextMenuConfigurationElementOrder) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContextMenuConfiguration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiContextMenuConfiguration {
        main.never()
    }
}

/// `UIKit.UIContextMenuConfiguration.ElementOrder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIContextMenuConfiguration.ElementOrder")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiContextMenuConfigurationElementOrder(pub isize);

impl UiContextMenuConfigurationElementOrder {
    /// `UIKit.UIContextMenuConfiguration.ElementOrder.automatic`.
    pub const AUTOMATIC: UiContextMenuConfigurationElementOrder =
        UiContextMenuConfigurationElementOrder(0);

    /// `UIKit.UIContextMenuConfiguration.ElementOrder.priority`.
    pub const PRIORITY: UiContextMenuConfigurationElementOrder =
        UiContextMenuConfigurationElementOrder(1);

    /// `UIKit.UIContextMenuConfiguration.ElementOrder.fixed`.
    pub const FIXED: UiContextMenuConfigurationElementOrder =
        UiContextMenuConfigurationElementOrder(2);
}

/// `UIKit.UIContextMenuInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIContextMenuInteraction", main_actor)
)]
pub struct UiContextMenuInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiContextMenuInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiContextMenuInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIContextMenuInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiContextMenuInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiContextMenuInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiContextMenuInteraction {
    /// `UIKit.UIContextMenuInteraction.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiContextMenuInteractionDelegate> {
        match self.absent {}
    }

    /// `UIKit.UIContextMenuInteraction.menuAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menuAppearance"))]
    pub fn menu_appearance(&self) -> UiContextMenuInteractionAppearance {
        match self.absent {}
    }

    /// `UIKit.UIContextMenuInteraction.init(delegate:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(delegate:)"))]
    pub fn with_delegate(
        main: MainThread,
        delegate: &AnyUiContextMenuInteractionDelegate,
    ) -> UiContextMenuInteraction {
        let _ = delegate;
        main.never()
    }

    /// `UIKit.UIContextMenuInteraction.location(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "location(in:)"))]
    pub fn location(&self, view: Option<&UiView>) -> CgPoint {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIContextMenuInteraction.updateVisibleMenu(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateVisibleMenu(_:)", callback = "during")
    )]
    pub fn update_visible_menu(&self, block: Box<dyn FnMut(UiMenu) -> UiMenu>) {
        let _ = block;
        match self.absent {}
    }

    /// `UIKit.UIContextMenuInteraction.dismissMenu()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dismissMenu()"))]
    pub fn dismiss_menu(&self) {
        match self.absent {}
    }

    /// `UIKit.UIContextMenuInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIContextMenuInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIContextMenuInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}
