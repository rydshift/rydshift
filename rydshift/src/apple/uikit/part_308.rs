// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTabBarController {
    /// `UIKit.UITabBarController.mode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mode"))]
    pub fn mode(&self) -> UiTabBarControllerMode {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.mode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mode", set))]
    pub fn set_mode(&self, value: UiTabBarControllerMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.sidebar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sidebar"))]
    pub fn sidebar(&self) -> UiTabBarControllerSidebar {
        match self.absent {}
    }

    /// `UIKit.UITabBarController.customizationIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationIdentifier"))]
    pub fn customization_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.customizationIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "customizationIdentifier", set)
    )]
    pub fn set_customization_identifier(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.compactTabIdentifiers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "compactTabIdentifiers"))]
    pub fn compact_tab_identifiers(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.compactTabIdentifiers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "compactTabIdentifiers", set)
    )]
    pub fn set_compact_tab_identifiers(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.selectedTab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedTab"))]
    pub fn selected_tab(&self) -> Option<UiTab> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.selectedTab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedTab", set))]
    pub fn set_selected_tab(&self, value: Option<&UiTab>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.tabs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabs"))]
    pub fn tabs(&self) -> Vec<UiTab> {
        match self.absent {}
    }
}

impl UiTabBarController {
    /// Sets `UIKit.UITabBarController.tabs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabs", set))]
    pub fn set_tabs(&self, value: &[&UiTab]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.setTabs(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setTabs(_:animated:)"))]
    pub fn set_tabs_animated(&self, tabs: &[&UiTab], animated: bool) {
        let _ = (tabs, animated);
        match self.absent {}
    }

    /// `UIKit.UITabBarController.tab(forIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tab(forIdentifier:)"))]
    pub fn tab(&self, identifier: &str) -> Option<UiTab> {
        let _ = identifier;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.init(tabs:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(tabs:)"))]
    pub fn with_tabs(main: MainThread, tabs: &[&UiTab]) -> UiTabBarController {
        let _ = tabs;
        main.never()
    }

    /// `UIKit.UITabBarController.isTabBarHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTabBarHidden"))]
    pub fn is_tab_bar_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.isTabBarHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTabBarHidden", set))]
    pub fn set_is_tab_bar_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.setTabBarHidden(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setTabBarHidden(_:animated:)")
    )]
    pub fn set_tab_bar_hidden(&self, hidden: bool, animated: bool) {
        let _ = (hidden, animated);
        match self.absent {}
    }

    /// `UIKit.UITabBarController.contentLayoutGuide`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "contentLayoutGuide",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn content_layout_guide(&self, since: SinceIos26_0Catalyst26_0) -> UiLayoutGuide {
        let _ = since;
        match self.absent {}
    }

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
}

impl UiTabBarController {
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
}
