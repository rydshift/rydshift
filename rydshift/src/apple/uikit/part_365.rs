// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTabBarController {
    /// `UIKit.UITabBarController.viewControllers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewControllers"))]
    pub fn view_controllers(&self) -> Option<Vec<UiViewController>> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.viewControllers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewControllers", set))]
    pub fn set_view_controllers(&self, value: Option<&[&UiViewController]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.setViewControllers(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setViewControllers(_:animated:)")
    )]
    pub fn set_view_controllers_animated(
        &self,
        view_controllers: Option<&[&UiViewController]>,
        animated: bool,
    ) {
        let _ = (view_controllers, animated);
        match self.absent {}
    }

    /// `UIKit.UITabBarController.selectedViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedViewController"))]
    pub fn selected_view_controller(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.selectedViewController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectedViewController", set)
    )]
    pub fn set_selected_view_controller(&self, value: Option<&UiViewController>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.selectedIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedIndex"))]
    pub fn selected_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.selectedIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedIndex", set))]
    pub fn set_selected_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.moreNavigationController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "moreNavigationController"))]
    pub fn more_navigation_controller(&self) -> UiNavigationController {
        match self.absent {}
    }

    /// `UIKit.UITabBarController.customizableViewControllers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "customizableViewControllers")
    )]
    pub fn customizable_view_controllers(&self) -> Option<Vec<UiViewController>> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.customizableViewControllers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "customizableViewControllers", set)
    )]
    pub fn set_customizable_view_controllers(&self, value: Option<&[&UiViewController]>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiTabBarController {
    /// `UIKit.UITabBarController.tabBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabBar"))]
    pub fn tab_bar(&self) -> UiTabBar {
        match self.absent {}
    }

    /// `UIKit.UITabBarController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiTabBarController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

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

/// `any UIKit.UITabBarControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITabBarControllerDelegate", main_actor)
)]
pub struct AnyUiTabBarControllerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTabBarControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTabBarControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTabBarControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiTabBarControllerDelegate {
    /// An object that conforms to `UIKit.UITabBarControllerDelegate` by `value`'s impl of `UiTabBarControllerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiTabBarControllerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiTabBarControllerDelegate {
        let _ = value;
        main.never()
    }
}
