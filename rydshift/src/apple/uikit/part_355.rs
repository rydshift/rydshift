// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSheetPresentationController {
    /// Sets `UIKit.UISheetPresentationController.prefersScrollingExpandsWhenScrolledToEdge`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prefersScrollingExpandsWhenScrolledToEdge", set)
    )]
    pub fn set_prefers_scrolling_expands_when_scrolled_to_edge(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISheetPresentationController.animateChanges(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "animateChanges(_:)", callback = "during")
    )]
    pub fn animate_changes(&self, changes: Box<dyn FnMut()>) {
        let _ = changes;
        match self.absent {}
    }

    /// `UIKit.UISheetPresentationController.init(presentedViewController:presenting:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(presentedViewController:presenting:)")
    )]
    pub fn with_presented_view_controller_presenting(
        main: MainThread,
        presented_view_controller: &UiViewController,
        presenting_view_controller: Option<&UiViewController>,
    ) -> UiSheetPresentationController {
        let _ = (presented_view_controller, presenting_view_controller);
        main.never()
    }
}

/// `any UIKit.UISheetPresentationControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UISheetPresentationControllerDelegate", main_actor)
)]
pub struct AnyUiSheetPresentationControllerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiSheetPresentationControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiSheetPresentationControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiSheetPresentationControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiSheetPresentationControllerDelegate {
    /// An object that conforms to `UIKit.UISheetPresentationControllerDelegate` by `value`'s impl of `UiSheetPresentationControllerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiSheetPresentationControllerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiSheetPresentationControllerDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UISheetPresentationControllerDelegate`, which a type conforms to through an adapter: `AnyUiSheetPresentationControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UISheetPresentationControllerDelegate")
)]
pub trait UiSheetPresentationControllerDelegate: Sized + 'static {
    /// `UIKit.UISheetPresentationControllerDelegate.adaptivePresentationStyle(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "adaptivePresentationStyle(for:)")
    )]
    fn adaptive_presentation_style_for(
        &self,
        main: MainThread,
        controller: UiPresentationController,
    ) -> UiModalPresentationStyle {
        let _ = controller;
        main.never()
    }

    /// `UIKit.UISheetPresentationControllerDelegate.adaptivePresentationStyle(for:traitCollection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "adaptivePresentationStyle(for:traitCollection:)")
    )]
    fn adaptive_presentation_style_for_trait_collection(
        &self,
        main: MainThread,
        controller: UiPresentationController,
        trait_collection: UiTraitCollection,
    ) -> UiModalPresentationStyle {
        let _ = (controller, trait_collection);
        main.never()
    }

    /// `UIKit.UISheetPresentationControllerDelegate.presentationControllerDidAttemptToDismiss(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "presentationControllerDidAttemptToDismiss(_:)")
    )]
    fn presentation_controller_did_attempt_to_dismiss(
        &self,
        main: MainThread,
        presentation_controller: UiPresentationController,
    ) {
        let _ = presentation_controller;
        main.never()
    }

    /// `UIKit.UISheetPresentationControllerDelegate.presentationControllerDidDismiss(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "presentationControllerDidDismiss(_:)")
    )]
    fn presentation_controller_did_dismiss(
        &self,
        main: MainThread,
        presentation_controller: UiPresentationController,
    ) {
        let _ = presentation_controller;
        main.never()
    }

    /// `UIKit.UISheetPresentationControllerDelegate.presentationController(_:prepare:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "presentationController(_:prepare:)")
    )]
    fn presentation_controller_prepare(
        &self,
        main: MainThread,
        presentation_controller: UiPresentationController,
        adaptive_presentation_controller: UiPresentationController,
    ) {
        let _ = (presentation_controller, adaptive_presentation_controller);
        main.never()
    }

    /// `UIKit.UISheetPresentationControllerDelegate.presentationControllerShouldDismiss(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "presentationControllerShouldDismiss(_:)")
    )]
    fn presentation_controller_should_dismiss(
        &self,
        main: MainThread,
        presentation_controller: UiPresentationController,
    ) -> bool {
        let _ = presentation_controller;
        main.never()
    }

    /// `UIKit.UISheetPresentationControllerDelegate.presentationController(_:viewControllerForAdaptivePresentationStyle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "presentationController(_:viewControllerForAdaptivePresentationStyle:)"
        )
    )]
    fn presentation_controller_view_controller_for_adaptive_presentation_style(
        &self,
        main: MainThread,
        controller: UiPresentationController,
        style: UiModalPresentationStyle,
    ) -> Option<UiViewController> {
        let _ = (controller, style);
        main.never()
    }

    /// `UIKit.UISheetPresentationControllerDelegate.presentationControllerWillDismiss(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "presentationControllerWillDismiss(_:)")
    )]
    fn presentation_controller_will_dismiss(
        &self,
        main: MainThread,
        presentation_controller: UiPresentationController,
    ) {
        let _ = presentation_controller;
        main.never()
    }

    /// `UIKit.UISheetPresentationControllerDelegate.presentationController(_:willPresentWithAdaptiveStyle:transitionCoordinator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "presentationController(_:willPresentWithAdaptiveStyle:transitionCoordinator:)"
        )
    )]
    fn presentation_controller_will_present_with_adaptive_style_transition_coordinator(
        &self,
        main: MainThread,
        presentation_controller: UiPresentationController,
        style: UiModalPresentationStyle,
        transition_coordinator: Option<AnyUiViewControllerTransitionCoordinator>,
    ) {
        let _ = (presentation_controller, style, transition_coordinator);
        main.never()
    }

    /// `UIKit.UISheetPresentationControllerDelegate.sheetPresentationControllerDidChangeSelectedDetentIdentifier(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "sheetPresentationControllerDidChangeSelectedDetentIdentifier(_:)"
        )
    )]
    fn sheet_presentation_controller_did_change_selected_detent_identifier(
        &self,
        main: MainThread,
        sheet_presentation_controller: UiSheetPresentationController,
    ) {
        let _ = sheet_presentation_controller;
        main.never()
    }
}
