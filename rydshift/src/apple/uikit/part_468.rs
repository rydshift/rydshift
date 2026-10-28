// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewController {
    /// `UIKit.UIViewController.viewSafeAreaInsetsDidChange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "viewSafeAreaInsetsDidChange()")
    )]
    pub fn view_safe_area_insets_did_change(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.addKeyCommand(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addKeyCommand(_:)"))]
    pub fn add_key_command(&self, key_command: &UiKeyCommand) {
        let _ = key_command;
        match self.absent {}
    }

    /// `UIKit.UIViewController.removeKeyCommand(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeKeyCommand(_:)"))]
    pub fn remove_key_command(&self, key_command: &UiKeyCommand) {
        let _ = key_command;
        match self.absent {}
    }

    /// `UIKit.UIViewController.performsActionsWhilePresentingModally`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "performsActionsWhilePresentingModally")
    )]
    pub fn performs_actions_while_presenting_modally(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIViewController.extensionContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "extensionContext"))]
    pub fn extension_context(&self) -> Option<NsExtensionContext> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.presentationController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentationController"))]
    pub fn presentation_controller(&self) -> Option<UiPresentationController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.sheetPresentationController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sheetPresentationController")
    )]
    pub fn sheet_presentation_controller(&self) -> Option<UiSheetPresentationController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.popoverPresentationController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "popoverPresentationController")
    )]
    pub fn popover_presentation_controller(&self) -> Option<UiPopoverPresentationController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.activePresentationController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "activePresentationController")
    )]
    pub fn active_presentation_controller(&self) -> Option<UiPresentationController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.isModalInPresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isModalInPresentation"))]
    pub fn is_modal_in_presentation(&self) -> bool {
        match self.absent {}
    }
}

impl UiViewController {
    /// Sets `UIKit.UIViewController.isModalInPresentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isModalInPresentation", set)
    )]
    pub fn set_is_modal_in_presentation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.childForScreenEdgesDeferringSystemGestures`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "childForScreenEdgesDeferringSystemGestures")
    )]
    pub fn child_for_screen_edges_deferring_system_gestures(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.setNeedsUpdateOfScreenEdgesDeferringSystemGestures()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNeedsUpdateOfScreenEdgesDeferringSystemGestures()")
    )]
    pub fn set_needs_update_of_screen_edges_deferring_system_gestures(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.childForHomeIndicatorAutoHidden`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "childForHomeIndicatorAutoHidden")
    )]
    pub fn child_for_home_indicator_auto_hidden(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.prefersHomeIndicatorAutoHidden`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prefersHomeIndicatorAutoHidden")
    )]
    pub fn prefers_home_indicator_auto_hidden(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIViewController.setNeedsUpdateOfHomeIndicatorAutoHidden()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNeedsUpdateOfHomeIndicatorAutoHidden()")
    )]
    pub fn set_needs_update_of_home_indicator_auto_hidden(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.childViewControllerForPointerLock`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "childViewControllerForPointerLock")
    )]
    pub fn child_view_controller_for_pointer_lock(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.prefersPointerLocked`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefersPointerLocked"))]
    pub fn prefers_pointer_locked(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIViewController.setNeedsUpdateOfPrefersPointerLocked()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNeedsUpdateOfPrefersPointerLocked()")
    )]
    pub fn set_needs_update_of_prefers_pointer_locked(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.setNeedsUpdateContentUnavailableConfiguration()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNeedsUpdateContentUnavailableConfiguration()")
    )]
    pub fn set_needs_update_content_unavailable_configuration(&self) {
        match self.absent {}
    }
}
