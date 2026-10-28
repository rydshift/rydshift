// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewController {
    /// `UIKit.UIViewController.showDetailTargetDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showDetailTargetDidChangeNotification")
    )]
    pub fn show_detail_target_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIViewController.hierarchyInconsistencyException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "hierarchyInconsistencyException")
    )]
    pub fn hierarchy_inconsistency_exception(main: MainThread) -> NsExceptionName {
        main.never()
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
}

impl UiViewController {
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

    /// `UIKit.UIViewController.tabBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabBarItem"))]
    pub fn tab_bar_item(&self) -> Option<UiTabBarItem> {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.tabBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabBarItem", set))]
    pub fn set_tab_bar_item(&self, value: Option<&UiTabBarItem>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.tabBarController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabBarController"))]
    pub fn tab_bar_controller(&self) -> Option<UiTabBarController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.childViewControllerForTouchBar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "childViewControllerForTouchBar",
            available = "macCatalyst 18.0"
        )
    )]
    pub fn child_view_controller_for_touch_bar(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.setNeedsTouchBarUpdate()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNeedsTouchBarUpdate()", available = "macCatalyst 18.0")
    )]
    pub fn set_needs_touch_bar_update(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiViewController {
        main.never()
    }

    /// `UIKit.UIViewController.setNeedsFocusUpdate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNeedsFocusUpdate()"))]
    pub fn set_needs_focus_update(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.updateFocusIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateFocusIfNeeded()"))]
    pub fn update_focus_if_needed(&self) {
        match self.absent {}
    }
}

impl UiViewController {
    /// `UIKit.UIViewController.shouldUpdateFocus(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "shouldUpdateFocus(in:)"))]
    pub fn should_update_focus(&self, context: &UiFocusUpdateContext) -> bool {
        let _ = context;
        match self.absent {}
    }

    /// `UIKit.UIViewController.didUpdateFocus(in:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didUpdateFocus(in:with:)"))]
    pub fn did_update_focus(
        &self,
        context: &UiFocusUpdateContext,
        coordinator: &UiFocusAnimationCoordinator,
    ) {
        let _ = (context, coordinator);
        match self.absent {}
    }

    /// `UIKit.UIViewController.traitCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitCollection"))]
    pub fn trait_collection(&self) -> UiTraitCollection {
        match self.absent {}
    }

    /// `UIKit.UIViewController.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIViewController.beginRequest(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginRequest(with:)"))]
    pub fn begin_request(&self, context: &NsExtensionContext) {
        let _ = context;
        match self.absent {}
    }
}
