// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITabBarController.Sidebar.Delegate`, which a type conforms to through an adapter: `AnyUiTabBarControllerSidebarDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UITabBarController.Sidebar.Delegate")
)]
pub trait UiTabBarControllerSidebarDelegate: Sized + 'static {
    optional_requirement!("tabBarController(_:sidebar:contextMenuConfigurationFor:)" fn tab_bar_controller_sidebar_context_menu_configuration_for(&self, main: MainThread, tab_bar_controller: UiTabBarController, sidebar: UiTabBarControllerSidebar, tab: UiTab) -> Option<UiContextMenuConfiguration>);
    optional_requirement!("tabBarController(_:sidebar:didEndDisplaying:)" fn tab_bar_controller_sidebar_did_end_displaying(&self, main: MainThread, tab_bar_controller: UiTabBarController, sidebar: UiTabBarControllerSidebar, tab: UiTab));
    optional_requirement!("tabBarController(_:sidebar:itemFor:)" fn tab_bar_controller_sidebar_item_for(&self, main: MainThread, tab_bar_controller: UiTabBarController, sidebar: UiTabBarControllerSidebar, request: UiTabSidebarItemRequest) -> UiTabSidebarItem);
    optional_requirement!("tabBarController(_:sidebar:leadingSwipeActionsConfigurationFor:)" fn tab_bar_controller_sidebar_leading_swipe_actions_configuration_for(&self, main: MainThread, tab_bar_controller: UiTabBarController, sidebar: UiTabBarControllerSidebar, tab: UiTab) -> Option<UiSwipeActionsConfiguration>);
    optional_requirement!("tabBarController(_:sidebar:trailingSwipeActionsConfigurationFor:)" fn tab_bar_controller_sidebar_trailing_swipe_actions_configuration_for(&self, main: MainThread, tab_bar_controller: UiTabBarController, sidebar: UiTabBarControllerSidebar, tab: UiTab) -> Option<UiSwipeActionsConfiguration>);
    optional_requirement!("tabBarController(_:sidebar:update:)" fn tab_bar_controller_sidebar_update(&self, main: MainThread, tab_bar_controller: UiTabBarController, sidebar: UiTabBarControllerSidebar, item: UiTabSidebarItem));
    optional_requirement!("tabBarController(_:sidebarVisibilityWillChange:animator:)" fn tab_bar_controller_sidebar_visibility_will_change_animator(&self, main: MainThread, tab_bar_controller: UiTabBarController, sidebar: UiTabBarControllerSidebar, animator: AnyUiTabBarControllerSidebarAnimating));
    optional_requirement!("tabBarController(_:sidebar:willBeginDisplaying:)" fn tab_bar_controller_sidebar_will_begin_displaying(&self, main: MainThread, tab_bar_controller: UiTabBarController, sidebar: UiTabBarControllerSidebar, tab: UiTab));
}

/// `UIKit.UITabBarController.Sidebar.Layout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITabBarController.Sidebar.Layout")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTabBarControllerSidebarLayout(pub isize);

impl UiTabBarControllerSidebarLayout {
    /// `UIKit.UITabBarController.Sidebar.Layout.automatic`.
    pub const AUTOMATIC: UiTabBarControllerSidebarLayout = UiTabBarControllerSidebarLayout(0);

    /// `UIKit.UITabBarController.Sidebar.Layout.overlap`.
    pub const OVERLAP: UiTabBarControllerSidebarLayout = UiTabBarControllerSidebarLayout(1);

    /// `UIKit.UITabBarController.Sidebar.Layout.tile`.
    pub const TILE: UiTabBarControllerSidebarLayout = UiTabBarControllerSidebarLayout(2);
}

/// `any UIKit.UITabBarDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITabBarDelegate", main_actor)
)]
pub struct AnyUiTabBarDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTabBarDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTabBarDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTabBarDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiTabBarDelegate {
    /// An object that conforms to `UIKit.UITabBarDelegate` by `value`'s impl of `UiTabBarDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiTabBarDelegate>(main: MainThread, value: T) -> AnyUiTabBarDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UITabBarDelegate`, which a type conforms to through an adapter: `AnyUiTabBarDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UITabBarDelegate"))]
pub trait UiTabBarDelegate: Sized + 'static {
    optional_requirement!("tabBar(_:didBeginCustomizing:)" fn tab_bar_did_begin_customizing(&self, main: MainThread, tab_bar: UiTabBar, items: Vec<UiTabBarItem>));
    optional_requirement!("tabBar(_:didEndCustomizing:changed:)" fn tab_bar_did_end_customizing_changed(&self, main: MainThread, tab_bar: UiTabBar, items: Vec<UiTabBarItem>, changed: bool));
    optional_requirement!("tabBar(_:didSelect:)" fn tab_bar_did_select(&self, main: MainThread, tab_bar: UiTabBar, item: UiTabBarItem));
    optional_requirement!("tabBar(_:willBeginCustomizing:)" fn tab_bar_will_begin_customizing(&self, main: MainThread, tab_bar: UiTabBar, items: Vec<UiTabBarItem>));
    optional_requirement!("tabBar(_:willEndCustomizing:changed:)" fn tab_bar_will_end_customizing_changed(&self, main: MainThread, tab_bar: UiTabBar, items: Vec<UiTabBarItem>, changed: bool));
}

/// `UIKit.UITabBarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITabBarItem", main_actor)
)]
pub struct UiTabBarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTabBarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTabBarItem {
    /// The value as a `UIKit.UIBarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_bar_item(&self) -> UiBarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITabBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTabBarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTabBarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
