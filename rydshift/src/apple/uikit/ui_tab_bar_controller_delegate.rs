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
    optional_requirement!("tabBarController(_:animationControllerForTransitionFrom:to:)" fn tab_bar_controller_animation_controller_for_transition_from_to(&self, main: MainThread, tab_bar_controller: UiTabBarController, from_vc: UiViewController, to_vc: UiViewController) -> Option<AnyUiViewControllerAnimatedTransitioning>);
    optional_requirement!("tabBarController(_:didEndCustomizing:changed:)" fn tab_bar_controller_did_end_customizing_changed(&self, main: MainThread, tab_bar_controller: UiTabBarController, view_controllers: Vec<UiViewController>, changed: bool));
    optional_requirement!("tabBarControllerDidEndEditing(_:)" fn tab_bar_controller_did_end_editing(&self, main: MainThread, tab_bar_controller: UiTabBarController));
    optional_requirement!("tabBarController(_:didSelect:)" fn tab_bar_controller_did_select(&self, main: MainThread, tab_bar_controller: UiTabBarController, view_controller: UiViewController));
    optional_requirement!("tabBarController(_:didSelectTab:previousTab:)" fn tab_bar_controller_did_select_tab_previous_tab(&self, main: MainThread, tab_bar_controller: UiTabBarController, selected_tab: UiTab, previous_tab: Option<UiTab>));
    optional_requirement!("tabBarController(_:displayOrderDidChangeFor:)" fn tab_bar_controller_display_order_did_change_for(&self, main: MainThread, tab_bar_controller: UiTabBarController, group: UiTabGroup));
    optional_requirement!("tabBarController(_:displayedViewControllersFor:proposedViewControllers:)" fn tab_bar_controller_displayed_view_controllers_for_proposed_view_controllers(&self, main: MainThread, tab_bar_controller: UiTabBarController, tab: UiTab, proposed_view_controllers: Vec<UiViewController>) -> Vec<UiViewController>);
    optional_requirement!("tabBarController(_:interactionControllerFor:)" fn tab_bar_controller_interaction_controller_for(&self, main: MainThread, tab_bar_controller: UiTabBarController, animation_controller: AnyUiViewControllerAnimatedTransitioning) -> Option<AnyUiViewControllerInteractiveTransitioning>);
    optional_requirement!("tabBarControllerPreferredInterfaceOrientationForPresentation(_:)" fn tab_bar_controller_preferred_interface_orientation_for_presentation(&self, main: MainThread, tab_bar_controller: UiTabBarController) -> UiInterfaceOrientation);
    optional_requirement!("tabBarController(_:shouldSelect:)" fn tab_bar_controller_should_select(&self, main: MainThread, tab_bar_controller: UiTabBarController, view_controller: UiViewController) -> bool);
    optional_requirement!("tabBarController(_:shouldSelectTab:)" fn tab_bar_controller_should_select_tab(&self, main: MainThread, tab_bar_controller: UiTabBarController, tab: UiTab) -> bool);
    optional_requirement!("tabBarControllerSupportedInterfaceOrientations(_:)" fn tab_bar_controller_supported_interface_orientations(&self, main: MainThread, tab_bar_controller: UiTabBarController) -> UiInterfaceOrientationMask);
    optional_requirement!("tabBarController(_:tab:acceptItemsFrom:)" fn tab_bar_controller_tab_accept_items_from(&self, main: MainThread, tab_bar_controller: UiTabBarController, tab: UiTab, session: AnyUiDropSession));
    optional_requirement!("tabBarController(_:tab:operationForAcceptingItemsFrom:)" fn tab_bar_controller_tab_operation_for_accepting_items_from(&self, main: MainThread, tab_bar_controller: UiTabBarController, tab: UiTab, session: AnyUiDropSession) -> UiDropOperation);
    optional_requirement!("tabBarController(_:visibilityDidChangeFor:)" fn tab_bar_controller_visibility_did_change_for(&self, main: MainThread, tab_bar_controller: UiTabBarController, tabs: Vec<UiTab>));
    optional_requirement!("tabBarController(_:willBeginCustomizing:)" fn tab_bar_controller_will_begin_customizing(&self, main: MainThread, tab_bar_controller: UiTabBarController, view_controllers: Vec<UiViewController>));
    optional_requirement!("tabBarControllerWillBeginEditing(_:)" fn tab_bar_controller_will_begin_editing(&self, main: MainThread, tab_bar_controller: UiTabBarController));
    optional_requirement!("tabBarController(_:willEndCustomizing:changed:)" fn tab_bar_controller_will_end_customizing_changed(&self, main: MainThread, tab_bar_controller: UiTabBarController, view_controllers: Vec<UiViewController>, changed: bool));
}

/// `UIKit.UITabBarController.Mode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UITabBarController.Mode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTabBarControllerMode(pub isize);

impl UiTabBarControllerMode {
    /// `UIKit.UITabBarController.Mode.automatic`.
    pub const AUTOMATIC: UiTabBarControllerMode = UiTabBarControllerMode(0);

    /// `UIKit.UITabBarController.Mode.tabBar`.
    pub const TAB_BAR: UiTabBarControllerMode = UiTabBarControllerMode(1);

    /// `UIKit.UITabBarController.Mode.tabSidebar`.
    pub const TAB_SIDEBAR: UiTabBarControllerMode = UiTabBarControllerMode(2);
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
