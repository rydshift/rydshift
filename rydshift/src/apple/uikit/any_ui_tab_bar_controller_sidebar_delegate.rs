// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UITabBarController.Sidebar.Delegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITabBarController.Sidebar.Delegate", main_actor)
)]
pub struct AnyUiTabBarControllerSidebarDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTabBarControllerSidebarDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTabBarControllerSidebarDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTabBarControllerSidebarDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiTabBarControllerSidebarDelegate {
    /// An object that conforms to `UIKit.UITabBarController.Sidebar.Delegate` by `value`'s impl of `UiTabBarControllerSidebarDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiTabBarControllerSidebarDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiTabBarControllerSidebarDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UITabBarController.Sidebar.Delegate`, which a type conforms to through an adapter: `AnyUiTabBarControllerSidebarDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UITabBarController.Sidebar.Delegate")
)]
pub trait UiTabBarControllerSidebarDelegate: Sized + 'static {
    /// `UIKit.UITabBarController.Sidebar.Delegate.tabBarController(_:sidebar:contextMenuConfigurationFor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "tabBarController(_:sidebar:contextMenuConfigurationFor:)"
        )
    )]
    fn tab_bar_controller_sidebar_context_menu_configuration_for(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        sidebar: UiTabBarControllerSidebar,
        tab: UiTab,
    ) -> Option<UiContextMenuConfiguration> {
        let _ = (tab_bar_controller, sidebar, tab);
        main.never()
    }

    /// `UIKit.UITabBarController.Sidebar.Delegate.tabBarController(_:sidebar:didEndDisplaying:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBarController(_:sidebar:didEndDisplaying:)")
    )]
    fn tab_bar_controller_sidebar_did_end_displaying(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        sidebar: UiTabBarControllerSidebar,
        tab: UiTab,
    ) {
        let _ = (tab_bar_controller, sidebar, tab);
        main.never()
    }

    /// `UIKit.UITabBarController.Sidebar.Delegate.tabBarController(_:sidebar:itemFor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBarController(_:sidebar:itemFor:)")
    )]
    fn tab_bar_controller_sidebar_item_for(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        sidebar: UiTabBarControllerSidebar,
        request: UiTabSidebarItemRequest,
    ) -> UiTabSidebarItem {
        let _ = (tab_bar_controller, sidebar, request);
        main.never()
    }

    /// `UIKit.UITabBarController.Sidebar.Delegate.tabBarController(_:sidebar:leadingSwipeActionsConfigurationFor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "tabBarController(_:sidebar:leadingSwipeActionsConfigurationFor:)"
        )
    )]
    fn tab_bar_controller_sidebar_leading_swipe_actions_configuration_for(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        sidebar: UiTabBarControllerSidebar,
        tab: UiTab,
    ) -> Option<UiSwipeActionsConfiguration> {
        let _ = (tab_bar_controller, sidebar, tab);
        main.never()
    }

    /// `UIKit.UITabBarController.Sidebar.Delegate.tabBarController(_:sidebar:trailingSwipeActionsConfigurationFor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "tabBarController(_:sidebar:trailingSwipeActionsConfigurationFor:)"
        )
    )]
    fn tab_bar_controller_sidebar_trailing_swipe_actions_configuration_for(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        sidebar: UiTabBarControllerSidebar,
        tab: UiTab,
    ) -> Option<UiSwipeActionsConfiguration> {
        let _ = (tab_bar_controller, sidebar, tab);
        main.never()
    }

    /// `UIKit.UITabBarController.Sidebar.Delegate.tabBarController(_:sidebar:update:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBarController(_:sidebar:update:)")
    )]
    fn tab_bar_controller_sidebar_update(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        sidebar: UiTabBarControllerSidebar,
        item: UiTabSidebarItem,
    ) {
        let _ = (tab_bar_controller, sidebar, item);
        main.never()
    }

    /// `UIKit.UITabBarController.Sidebar.Delegate.tabBarController(_:sidebarVisibilityWillChange:animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "tabBarController(_:sidebarVisibilityWillChange:animator:)"
        )
    )]
    fn tab_bar_controller_sidebar_visibility_will_change_animator(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        sidebar: UiTabBarControllerSidebar,
        animator: AnyUiTabBarControllerSidebarAnimating,
    ) {
        let _ = (tab_bar_controller, sidebar, animator);
        main.never()
    }

    /// `UIKit.UITabBarController.Sidebar.Delegate.tabBarController(_:sidebar:willBeginDisplaying:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBarController(_:sidebar:willBeginDisplaying:)")
    )]
    fn tab_bar_controller_sidebar_will_begin_displaying(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        sidebar: UiTabBarControllerSidebar,
        tab: UiTab,
    ) {
        let _ = (tab_bar_controller, sidebar, tab);
        main.never()
    }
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
