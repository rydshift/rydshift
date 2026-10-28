// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTabBarController {
    /// `UIKit.UITabBarController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiTabBarController> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UITabBarController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTabBarController {
        main.never()
    }

    /// `UIKit.UITabBarController.tabBar(_:didSelect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tabBar(_:didSelect:)"))]
    pub fn tab_bar_did_select(&self, tab_bar: &UiTabBar, item: &UiTabBarItem) {
        let _ = (tab_bar, item);
        match self.absent {}
    }

    /// `UIKit.UITabBarController.tabBar(_:willBeginCustomizing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tabBar(_:willBeginCustomizing:)")
    )]
    pub fn tab_bar_will_begin_customizing(&self, tab_bar: &UiTabBar, items: &[&UiTabBarItem]) {
        let _ = (tab_bar, items);
        match self.absent {}
    }

    /// `UIKit.UITabBarController.tabBar(_:didBeginCustomizing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tabBar(_:didBeginCustomizing:)")
    )]
    pub fn tab_bar_did_begin_customizing(&self, tab_bar: &UiTabBar, items: &[&UiTabBarItem]) {
        let _ = (tab_bar, items);
        match self.absent {}
    }

    /// `UIKit.UITabBarController.tabBar(_:willEndCustomizing:changed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tabBar(_:willEndCustomizing:changed:)")
    )]
    pub fn tab_bar_will_end_customizing_changed(
        &self,
        tab_bar: &UiTabBar,
        items: &[&UiTabBarItem],
        changed: bool,
    ) {
        let _ = (tab_bar, items, changed);
        match self.absent {}
    }

    /// `UIKit.UITabBarController.tabBar(_:didEndCustomizing:changed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tabBar(_:didEndCustomizing:changed:)")
    )]
    pub fn tab_bar_did_end_customizing_changed(
        &self,
        tab_bar: &UiTabBar,
        items: &[&UiTabBarItem],
        changed: bool,
    ) {
        let _ = (tab_bar, items, changed);
        match self.absent {}
    }
}

/// `UIKit.UITabBarController.Mode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITabBarController.Mode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTabBarControllerMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tabBar"))]
    TabBar,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tabSidebar"))]
    TabSidebar,
}

/// `UIKit.UITabBarController.Sidebar`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITabBarController.Sidebar", main_actor)
)]
pub struct UiTabBarControllerSidebar {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTabBarControllerSidebar {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTabBarControllerSidebar {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITabBarController.Sidebar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTabBarControllerSidebar> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTabBarControllerSidebar) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTabBarControllerSidebar {
    /// `UIKit.UITabBarController.Sidebar.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.Sidebar.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.Sidebar.preferredLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredLayout"))]
    pub fn preferred_layout(&self) -> UiTabBarControllerSidebarLayout {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.Sidebar.preferredLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredLayout", set))]
    pub fn set_preferred_layout(&self, value: UiTabBarControllerSidebarLayout) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.Sidebar.navigationOverflowItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "navigationOverflowItems",
            available = "iOS 18.2, macCatalyst 18.2"
        )
    )]
    pub fn navigation_overflow_items(
        &self,
        since: SinceIos18_2Catalyst18_2,
    ) -> Option<UiDeferredMenuElement> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.Sidebar.navigationOverflowItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "navigationOverflowItems",
            set,
            available = "iOS 18.2, macCatalyst 18.2"
        )
    )]
    pub fn set_navigation_overflow_items(
        &self,
        since: SinceIos18_2Catalyst18_2,
        value: Option<&UiDeferredMenuElement>,
    ) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UITabBarController.Sidebar.bottomBarView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomBarView"))]
    pub fn bottom_bar_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.Sidebar.bottomBarView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomBarView", set))]
    pub fn set_bottom_bar_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.Sidebar.reconfigureItem(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reconfigureItem(for:)"))]
    pub fn reconfigure_item(&self, tab: &UiTab) {
        let _ = tab;
        match self.absent {}
    }
}

/// `UIKit.UITabBarController.Sidebar.Layout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITabBarController.Sidebar.Layout")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTabBarControllerSidebarLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "overlap"))]
    Overlap,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tile"))]
    Tile,
}
