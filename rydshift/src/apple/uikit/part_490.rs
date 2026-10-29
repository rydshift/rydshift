// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewController {
    /// Sets `UIKit.UIViewController.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.didReceiveMemoryWarning()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didReceiveMemoryWarning()"))]
    pub fn did_receive_memory_warning(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.parent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parent"))]
    pub fn parent(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.presentedViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentedViewController"))]
    pub fn presented_view_controller(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.presentingViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentingViewController"))]
    pub fn presenting_view_controller(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.definesPresentationContext`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "definesPresentationContext")
    )]
    pub fn defines_presentation_context(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.definesPresentationContext`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "definesPresentationContext", set)
    )]
    pub fn set_defines_presentation_context(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.providesPresentationContextTransitionStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "providesPresentationContextTransitionStyle")
    )]
    pub fn provides_presentation_context_transition_style(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.providesPresentationContextTransitionStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "providesPresentationContextTransitionStyle", set)
    )]
    pub fn set_provides_presentation_context_transition_style(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.restoresFocusAfterTransition`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "restoresFocusAfterTransition")
    )]
    pub fn restores_focus_after_transition(&self) -> bool {
        match self.absent {}
    }
}

impl UiViewController {
    /// Sets `UIKit.UIViewController.restoresFocusAfterTransition`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "restoresFocusAfterTransition", set)
    )]
    pub fn set_restores_focus_after_transition(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.focusGroupIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusGroupIdentifier"))]
    pub fn focus_group_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.focusGroupIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusGroupIdentifier", set))]
    pub fn set_focus_group_identifier(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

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
}

impl UiViewController {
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
}
