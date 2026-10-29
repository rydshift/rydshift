// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UISheetPresentationController.Detent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISheetPresentationController.Detent", main_actor)
)]
pub struct UiSheetPresentationControllerDetent {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSheetPresentationControllerDetent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSheetPresentationControllerDetent {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISheetPresentationController.Detent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSheetPresentationControllerDetent> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSheetPresentationControllerDetent) -> bool {
        let _ = other;
        match self.absent {}
    }
}
