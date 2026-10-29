// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPresentationController {
    /// `UIKit.UIPresentationController.unregisterForTraitChanges(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "unregisterForTraitChanges(_:)")
    )]
    pub fn unregister_for_trait_changes(&self, registration: &AnyUiTraitChangeRegistration) {
        let _ = registration;
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.traitOverrides`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitOverrides"))]
    pub fn trait_overrides(&self) -> UiTraitOverrides {
        match self.absent {}
    }

    /// Sets `UIKit.UIPresentationController.traitOverrides`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitOverrides", set))]
    pub fn set_trait_overrides(&self, value: &UiTraitOverrides) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.presentingViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentingViewController"))]
    pub fn presenting_view_controller(&self) -> UiViewController {
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.presentedViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentedViewController"))]
    pub fn presented_view_controller(&self) -> UiViewController {
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.presentationStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentationStyle"))]
    pub fn presentation_style(&self) -> UiModalPresentationStyle {
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.containerView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "containerView"))]
    pub fn container_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiAdaptivePresentationControllerDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPresentationController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiAdaptivePresentationControllerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.init(presentedViewController:presenting:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(presentedViewController:presenting:)")
    )]
    pub fn with_presented_view_controller_presenting(
        main: MainThread,
        presented_view_controller: &UiViewController,
        presenting_view_controller: Option<&UiViewController>,
    ) -> UiPresentationController {
        let _ = (presented_view_controller, presenting_view_controller);
        main.never()
    }
}

impl UiPresentationController {
    /// `UIKit.UIPresentationController.adaptivePresentationStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "adaptivePresentationStyle"))]
    pub fn adaptive_presentation_style(&self) -> UiModalPresentationStyle {
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.adaptivePresentationStyle(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "adaptivePresentationStyle(for:)")
    )]
    pub fn adaptive_presentation_style_for(
        &self,
        trait_collection: &UiTraitCollection,
    ) -> UiModalPresentationStyle {
        let _ = trait_collection;
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.containerViewWillLayoutSubviews()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "containerViewWillLayoutSubviews()")
    )]
    pub fn container_view_will_layout_subviews(&self) {
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.containerViewDidLayoutSubviews()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "containerViewDidLayoutSubviews()")
    )]
    pub fn container_view_did_layout_subviews(&self) {
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.presentedView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentedView"))]
    pub fn presented_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.frameOfPresentedViewInContainerView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "frameOfPresentedViewInContainerView")
    )]
    pub fn frame_of_presented_view_in_container_view(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.shouldPresentInFullscreen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shouldPresentInFullscreen"))]
    pub fn should_present_in_fullscreen(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.shouldRemovePresentersView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shouldRemovePresentersView")
    )]
    pub fn should_remove_presenters_view(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.presentationTransitionWillBegin()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentationTransitionWillBegin()")
    )]
    pub fn presentation_transition_will_begin(&self) {
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.presentationTransitionDidEnd(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentationTransitionDidEnd(_:)")
    )]
    pub fn presentation_transition_did_end(&self, completed: bool) {
        let _ = completed;
        match self.absent {}
    }
}
