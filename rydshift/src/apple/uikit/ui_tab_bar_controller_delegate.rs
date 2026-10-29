// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITabBarControllerDelegate`, which a type conforms to through an adapter: `AnyUiTabBarControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UITabBarControllerDelegate")
)]
pub trait UiTabBarControllerDelegate: Sized + 'static {
    /// `UIKit.UITabBarControllerDelegate.tabBarController(_:animationControllerForTransitionFrom:to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "tabBarController(_:animationControllerForTransitionFrom:to:)"
        )
    )]
    fn tab_bar_controller_animation_controller_for_transition_from_to(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        from_vc: UiViewController,
        to_vc: UiViewController,
    ) -> Option<AnyUiViewControllerAnimatedTransitioning> {
        let _ = (tab_bar_controller, from_vc, to_vc);
        main.never()
    }

    /// `UIKit.UITabBarControllerDelegate.tabBarController(_:didEndCustomizing:changed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBarController(_:didEndCustomizing:changed:)")
    )]
    fn tab_bar_controller_did_end_customizing_changed(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        view_controllers: Vec<UiViewController>,
        changed: bool,
    ) {
        let _ = (tab_bar_controller, view_controllers, changed);
        main.never()
    }

    /// `UIKit.UITabBarControllerDelegate.tabBarControllerDidEndEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBarControllerDidEndEditing(_:)")
    )]
    fn tab_bar_controller_did_end_editing(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
    ) {
        let _ = tab_bar_controller;
        main.never()
    }

    /// `UIKit.UITabBarControllerDelegate.tabBarController(_:didSelect:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBarController(_:didSelect:)")
    )]
    fn tab_bar_controller_did_select(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        view_controller: UiViewController,
    ) {
        let _ = (tab_bar_controller, view_controller);
        main.never()
    }

    /// `UIKit.UITabBarControllerDelegate.tabBarController(_:didSelectTab:previousTab:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBarController(_:didSelectTab:previousTab:)")
    )]
    fn tab_bar_controller_did_select_tab_previous_tab(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        selected_tab: UiTab,
        previous_tab: Option<UiTab>,
    ) {
        let _ = (tab_bar_controller, selected_tab, previous_tab);
        main.never()
    }

    /// `UIKit.UITabBarControllerDelegate.tabBarController(_:displayOrderDidChangeFor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBarController(_:displayOrderDidChangeFor:)")
    )]
    fn tab_bar_controller_display_order_did_change_for(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        group: UiTabGroup,
    ) {
        let _ = (tab_bar_controller, group);
        main.never()
    }

    /// `UIKit.UITabBarControllerDelegate.tabBarController(_:displayedViewControllersFor:proposedViewControllers:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "tabBarController(_:displayedViewControllersFor:proposedViewControllers:)"
        )
    )]
    fn tab_bar_controller_displayed_view_controllers_for_proposed_view_controllers(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        tab: UiTab,
        proposed_view_controllers: Vec<UiViewController>,
    ) -> Vec<UiViewController> {
        let _ = (tab_bar_controller, tab, proposed_view_controllers);
        main.never()
    }

    /// `UIKit.UITabBarControllerDelegate.tabBarController(_:interactionControllerFor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBarController(_:interactionControllerFor:)")
    )]
    fn tab_bar_controller_interaction_controller_for(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        animation_controller: AnyUiViewControllerAnimatedTransitioning,
    ) -> Option<AnyUiViewControllerInteractiveTransitioning> {
        let _ = (tab_bar_controller, animation_controller);
        main.never()
    }

    /// `UIKit.UITabBarControllerDelegate.tabBarControllerPreferredInterfaceOrientationForPresentation(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "tabBarControllerPreferredInterfaceOrientationForPresentation(_:)"
        )
    )]
    fn tab_bar_controller_preferred_interface_orientation_for_presentation(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
    ) -> UiInterfaceOrientation {
        let _ = tab_bar_controller;
        main.never()
    }

    /// `UIKit.UITabBarControllerDelegate.tabBarController(_:shouldSelect:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBarController(_:shouldSelect:)")
    )]
    fn tab_bar_controller_should_select(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        view_controller: UiViewController,
    ) -> bool {
        let _ = (tab_bar_controller, view_controller);
        main.never()
    }

    /// `UIKit.UITabBarControllerDelegate.tabBarController(_:shouldSelectTab:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBarController(_:shouldSelectTab:)")
    )]
    fn tab_bar_controller_should_select_tab(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        tab: UiTab,
    ) -> bool {
        let _ = (tab_bar_controller, tab);
        main.never()
    }

    /// `UIKit.UITabBarControllerDelegate.tabBarControllerSupportedInterfaceOrientations(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBarControllerSupportedInterfaceOrientations(_:)")
    )]
    fn tab_bar_controller_supported_interface_orientations(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
    ) -> UiInterfaceOrientationMask {
        let _ = tab_bar_controller;
        main.never()
    }

    /// `UIKit.UITabBarControllerDelegate.tabBarController(_:tab:acceptItemsFrom:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBarController(_:tab:acceptItemsFrom:)")
    )]
    fn tab_bar_controller_tab_accept_items_from(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        tab: UiTab,
        session: AnyUiDropSession,
    ) {
        let _ = (tab_bar_controller, tab, session);
        main.never()
    }

    /// `UIKit.UITabBarControllerDelegate.tabBarController(_:tab:operationForAcceptingItemsFrom:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "tabBarController(_:tab:operationForAcceptingItemsFrom:)"
        )
    )]
    fn tab_bar_controller_tab_operation_for_accepting_items_from(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        tab: UiTab,
        session: AnyUiDropSession,
    ) -> UiDropOperation {
        let _ = (tab_bar_controller, tab, session);
        main.never()
    }

    /// `UIKit.UITabBarControllerDelegate.tabBarController(_:visibilityDidChangeFor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBarController(_:visibilityDidChangeFor:)")
    )]
    fn tab_bar_controller_visibility_did_change_for(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        tabs: Vec<UiTab>,
    ) {
        let _ = (tab_bar_controller, tabs);
        main.never()
    }

    /// `UIKit.UITabBarControllerDelegate.tabBarController(_:willBeginCustomizing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBarController(_:willBeginCustomizing:)")
    )]
    fn tab_bar_controller_will_begin_customizing(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        view_controllers: Vec<UiViewController>,
    ) {
        let _ = (tab_bar_controller, view_controllers);
        main.never()
    }

    /// `UIKit.UITabBarControllerDelegate.tabBarControllerWillBeginEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBarControllerWillBeginEditing(_:)")
    )]
    fn tab_bar_controller_will_begin_editing(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
    ) {
        let _ = tab_bar_controller;
        main.never()
    }

    /// `UIKit.UITabBarControllerDelegate.tabBarController(_:willEndCustomizing:changed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBarController(_:willEndCustomizing:changed:)")
    )]
    fn tab_bar_controller_will_end_customizing_changed(
        &self,
        main: MainThread,
        tab_bar_controller: UiTabBarController,
        view_controllers: Vec<UiViewController>,
        changed: bool,
    ) {
        let _ = (tab_bar_controller, view_controllers, changed);
        main.never()
    }
}
