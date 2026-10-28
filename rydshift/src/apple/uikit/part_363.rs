// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewController {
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
}

impl UiViewController {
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

    /// `UIKit.UIViewController.childForInterfaceOrientationLock`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "childForInterfaceOrientationLock",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn child_for_interface_orientation_lock(
        &self,
        since: SinceIos26_0Catalyst26_0,
    ) -> Option<UiViewController> {
        let _ = since;
        match self.absent {}
    }

    /// `UIKit.UIViewController.prefersInterfaceOrientationLocked`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "prefersInterfaceOrientationLocked",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn prefers_interface_orientation_locked(&self, since: SinceIos26_0Catalyst26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// `UIKit.UIViewController.setNeedsUpdateOfPrefersInterfaceOrientationLocked()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "setNeedsUpdateOfPrefersInterfaceOrientationLocked()",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_needs_update_of_prefers_interface_orientation_locked(
        &self,
        since: SinceIos26_0Catalyst26_0,
    ) {
        let _ = since;
        match self.absent {}
    }

    /// `UIKit.UIViewController.updateTraitsIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateTraitsIfNeeded()"))]
    pub fn update_traits_if_needed(&self) {
        match self.absent {}
    }
}
