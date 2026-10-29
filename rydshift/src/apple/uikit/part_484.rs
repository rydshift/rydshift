// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewController {
    /// `UIKit.UIViewController.tabBarController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabBarController"))]
    pub fn tab_bar_controller(&self) -> Option<UiTabBarController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.navigationItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "navigationItem"))]
    pub fn navigation_item(&self) -> UiNavigationItem {
        match self.absent {}
    }

    /// `UIKit.UIViewController.hidesBottomBarWhenPushed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hidesBottomBarWhenPushed"))]
    pub fn hides_bottom_bar_when_pushed(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.hidesBottomBarWhenPushed`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hidesBottomBarWhenPushed", set)
    )]
    pub fn set_hides_bottom_bar_when_pushed(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.navigationController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "navigationController"))]
    pub fn navigation_controller(&self) -> Option<UiNavigationController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.toolbarItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolbarItems"))]
    pub fn toolbar_items(&self) -> Option<Vec<UiBarButtonItem>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.toolbarItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolbarItems", set))]
    pub fn set_toolbar_items(&self, value: Option<&[&UiBarButtonItem]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.setToolbarItems(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setToolbarItems(_:animated:)")
    )]
    pub fn set_toolbar_items_animated(
        &self,
        toolbar_items: Option<&[&UiBarButtonItem]>,
        animated: bool,
    ) {
        let _ = (toolbar_items, animated);
        match self.absent {}
    }

    /// `UIKit.UIViewController.splitViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "splitViewController"))]
    pub fn split_view_controller(&self) -> Option<UiSplitViewController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.collapseSecondaryViewController(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collapseSecondaryViewController(_:for:)")
    )]
    pub fn collapse_secondary_view_controller(
        &self,
        secondary_view_controller: &UiViewController,
        split_view_controller: &UiSplitViewController,
    ) {
        let _ = (secondary_view_controller, split_view_controller);
        match self.absent {}
    }
}

impl UiViewController {
    /// `UIKit.UIViewController.separateSecondaryViewController(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "separateSecondaryViewController(for:)")
    )]
    pub fn separate_secondary_view_controller(
        &self,
        split_view_controller: &UiSplitViewController,
    ) -> Option<UiViewController> {
        let _ = split_view_controller;
        match self.absent {}
    }

    /// `UIKit.UIViewController.transitionCoordinator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transitionCoordinator"))]
    pub fn transition_coordinator(&self) -> Option<AnyUiViewControllerTransitionCoordinator> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.tab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tab"))]
    pub fn tab(&self) -> Option<UiTab> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiViewController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UIViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiViewController> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIViewController.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view", set))]
    pub fn set_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.loadView()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "loadView()"))]
    pub fn load_view(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.loadViewIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "loadViewIfNeeded()"))]
    pub fn load_view_if_needed(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.viewIfLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewIfLoaded"))]
    pub fn view_if_loaded(&self) -> Option<UiView> {
        match self.absent {}
    }
}
