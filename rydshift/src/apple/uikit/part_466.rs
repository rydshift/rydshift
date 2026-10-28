// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewController {
    /// `UIKit.UIViewController.interactionActivityTrackingBaseName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "interactionActivityTrackingBaseName")
    )]
    pub fn interaction_activity_tracking_base_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.interactionActivityTrackingBaseName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "interactionActivityTrackingBaseName", set)
    )]
    pub fn set_interaction_activity_tracking_base_name(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.isBeingPresented`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBeingPresented"))]
    pub fn is_being_presented(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIViewController.isBeingDismissed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBeingDismissed"))]
    pub fn is_being_dismissed(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIViewController.isMovingToParent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMovingToParent"))]
    pub fn is_moving_to_parent(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIViewController.isMovingFromParent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMovingFromParent"))]
    pub fn is_moving_from_parent(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIViewController.modalTransitionStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modalTransitionStyle"))]
    pub fn modal_transition_style(&self) -> UiModalTransitionStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.modalTransitionStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modalTransitionStyle", set))]
    pub fn set_modal_transition_style(&self, value: UiModalTransitionStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.preferredTransition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredTransition"))]
    pub fn preferred_transition(&self) -> Option<UiViewControllerTransition> {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.preferredTransition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredTransition", set))]
    pub fn set_preferred_transition(&self, value: Option<&UiViewControllerTransition>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiViewController {
    /// `UIKit.UIViewController.modalPresentationStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modalPresentationStyle"))]
    pub fn modal_presentation_style(&self) -> UiModalPresentationStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.modalPresentationStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "modalPresentationStyle", set)
    )]
    pub fn set_modal_presentation_style(&self, value: UiModalPresentationStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.modalPresentationCapturesStatusBarAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "modalPresentationCapturesStatusBarAppearance")
    )]
    pub fn modal_presentation_captures_status_bar_appearance(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.modalPresentationCapturesStatusBarAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "modalPresentationCapturesStatusBarAppearance", set)
    )]
    pub fn set_modal_presentation_captures_status_bar_appearance(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.disablesAutomaticKeyboardDismissal`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "disablesAutomaticKeyboardDismissal")
    )]
    pub fn disables_automatic_keyboard_dismissal(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIViewController.extendedLayoutIncludesOpaqueBars`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "extendedLayoutIncludesOpaqueBars")
    )]
    pub fn extended_layout_includes_opaque_bars(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.extendedLayoutIncludesOpaqueBars`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "extendedLayoutIncludesOpaqueBars", set)
    )]
    pub fn set_extended_layout_includes_opaque_bars(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.setContentScrollView(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setContentScrollView(_:for:)")
    )]
    pub fn set_content_scroll_view_for(
        &self,
        scroll_view: Option<&UiScrollView>,
        edge: NsDirectionalRectEdge,
    ) {
        let _ = (scroll_view, edge);
        match self.absent {}
    }

    /// `UIKit.UIViewController.contentScrollView(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contentScrollView(for:)"))]
    pub fn content_scroll_view(&self, edge: NsDirectionalRectEdge) -> Option<UiScrollView> {
        let _ = edge;
        match self.absent {}
    }

    /// `UIKit.UIViewController.preferredContentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredContentSize"))]
    pub fn preferred_content_size(&self) -> CgSize {
        match self.absent {}
    }
}

impl UiViewController {
    /// Sets `UIKit.UIViewController.preferredContentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredContentSize", set))]
    pub fn set_preferred_content_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.preferredStatusBarStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredStatusBarStyle"))]
    pub fn preferred_status_bar_style(&self) -> UiStatusBarStyle {
        match self.absent {}
    }

    /// `UIKit.UIViewController.prefersStatusBarHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefersStatusBarHidden"))]
    pub fn prefers_status_bar_hidden(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIViewController.preferredStatusBarUpdateAnimation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredStatusBarUpdateAnimation")
    )]
    pub fn preferred_status_bar_update_animation(&self) -> UiStatusBarAnimation {
        match self.absent {}
    }

    /// `UIKit.UIViewController.setNeedsStatusBarAppearanceUpdate()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNeedsStatusBarAppearanceUpdate()")
    )]
    pub fn set_needs_status_bar_appearance_update(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.show(_:sender:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "show(_:sender:)"))]
    pub fn show(&self, vc: &UiViewController, sender: Option<&NsObject>) {
        let _ = (vc, sender);
        match self.absent {}
    }

    /// `UIKit.UIViewController.showDetailViewController(_:sender:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "showDetailViewController(_:sender:)")
    )]
    pub fn show_detail_view_controller(&self, vc: &UiViewController, sender: Option<&NsObject>) {
        let _ = (vc, sender);
        match self.absent {}
    }

    /// `UIKit.UIViewController.overrideUserInterfaceStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "overrideUserInterfaceStyle")
    )]
    pub fn override_user_interface_style(&self) -> UiUserInterfaceStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.overrideUserInterfaceStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "overrideUserInterfaceStyle", set)
    )]
    pub fn set_override_user_interface_style(&self, value: UiUserInterfaceStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.supportedInterfaceOrientations`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "supportedInterfaceOrientations")
    )]
    pub fn supported_interface_orientations(&self) -> UiInterfaceOrientationMask {
        match self.absent {}
    }
}
