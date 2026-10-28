// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewController {
    /// `UIKit.UIViewController.preferredInterfaceOrientationForPresentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredInterfaceOrientationForPresentation")
    )]
    pub fn preferred_interface_orientation_for_presentation(&self) -> UiInterfaceOrientation {
        match self.absent {}
    }

    /// `UIKit.UIViewController.setNeedsUpdateOfSupportedInterfaceOrientations()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNeedsUpdateOfSupportedInterfaceOrientations()")
    )]
    pub fn set_needs_update_of_supported_interface_orientations(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.isEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditing"))]
    pub fn is_editing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.isEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditing", set))]
    pub fn set_is_editing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.setEditing(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setEditing(_:animated:)"))]
    pub fn set_editing(&self, editing: bool, animated: bool) {
        let _ = (editing, animated);
        match self.absent {}
    }

    /// `UIKit.UIViewController.editButtonItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "editButtonItem"))]
    pub fn edit_button_item(&self) -> UiBarButtonItem {
        match self.absent {}
    }

    /// `UIKit.UIViewController.children`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "children"))]
    pub fn children(&self) -> Vec<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.addChild(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addChild(_:)"))]
    pub fn add_child(&self, child_controller: &UiViewController) {
        let _ = child_controller;
        match self.absent {}
    }

    /// `UIKit.UIViewController.removeFromParent()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeFromParent()"))]
    pub fn remove_from_parent(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.beginAppearanceTransition(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "beginAppearanceTransition(_:animated:)")
    )]
    pub fn begin_appearance_transition(&self, is_appearing: bool, animated: bool) {
        let _ = (is_appearing, animated);
        match self.absent {}
    }
}

impl UiViewController {
    /// `UIKit.UIViewController.endAppearanceTransition()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endAppearanceTransition()"))]
    pub fn end_appearance_transition(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.childForStatusBarStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "childForStatusBarStyle"))]
    pub fn child_for_status_bar_style(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.childForStatusBarHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "childForStatusBarHidden"))]
    pub fn child_for_status_bar_hidden(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.shouldAutomaticallyForwardAppearanceMethods`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shouldAutomaticallyForwardAppearanceMethods")
    )]
    pub fn should_automatically_forward_appearance_methods(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIViewController.willMove(toParent:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(toParent:)"))]
    pub fn will_move(&self, parent: Option<&UiViewController>) {
        let _ = parent;
        match self.absent {}
    }

    /// `UIKit.UIViewController.didMove(toParent:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(toParent:)"))]
    pub fn did_move(&self, parent: Option<&UiViewController>) {
        let _ = parent;
        match self.absent {}
    }

    /// `UIKit.UIViewController.restorationIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "restorationIdentifier"))]
    pub fn restoration_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.restorationIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "restorationIdentifier", set)
    )]
    pub fn set_restoration_identifier(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.encodeRestorableState(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encodeRestorableState(with:)")
    )]
    pub fn encode_restorable_state(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIViewController.decodeRestorableState(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "decodeRestorableState(with:)")
    )]
    pub fn decode_restorable_state(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

impl UiViewController {
    /// `UIKit.UIViewController.applicationFinishedRestoringState()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "applicationFinishedRestoringState()")
    )]
    pub fn application_finished_restoring_state(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.updateViewConstraints()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateViewConstraints()"))]
    pub fn update_view_constraints(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.transitioningDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transitioningDelegate"))]
    pub fn transitioning_delegate(&self) -> Option<AnyUiViewControllerTransitioningDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.transitioningDelegate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "transitioningDelegate", set)
    )]
    pub fn set_transitioning_delegate(
        &self,
        value: Option<&AnyUiViewControllerTransitioningDelegate>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.additionalSafeAreaInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "additionalSafeAreaInsets"))]
    pub fn additional_safe_area_insets(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.additionalSafeAreaInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "additionalSafeAreaInsets", set)
    )]
    pub fn set_additional_safe_area_insets(&self, value: UiEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.systemMinimumLayoutMargins`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "systemMinimumLayoutMargins")
    )]
    pub fn system_minimum_layout_margins(&self) -> NsDirectionalEdgeInsets {
        match self.absent {}
    }

    /// `UIKit.UIViewController.viewRespectsSystemMinimumLayoutMargins`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "viewRespectsSystemMinimumLayoutMargins")
    )]
    pub fn view_respects_system_minimum_layout_margins(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.viewRespectsSystemMinimumLayoutMargins`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "viewRespectsSystemMinimumLayoutMargins", set)
    )]
    pub fn set_view_respects_system_minimum_layout_margins(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.viewLayoutMarginsDidChange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "viewLayoutMarginsDidChange()")
    )]
    pub fn view_layout_margins_did_change(&self) {
        match self.absent {}
    }
}
