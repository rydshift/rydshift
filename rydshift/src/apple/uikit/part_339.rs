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
    optional_requirement!("adaptivePresentationStyle(for:)" fn adaptive_presentation_style_for(&self, main: MainThread, controller: UiPresentationController) -> UiModalPresentationStyle);
    optional_requirement!("adaptivePresentationStyle(for:traitCollection:)" fn adaptive_presentation_style_for_trait_collection(&self, main: MainThread, controller: UiPresentationController, trait_collection: UiTraitCollection) -> UiModalPresentationStyle);
    optional_requirement!("presentationControllerDidAttemptToDismiss(_:)" fn presentation_controller_did_attempt_to_dismiss(&self, main: MainThread, presentation_controller: UiPresentationController));
    optional_requirement!("presentationControllerDidDismiss(_:)" fn presentation_controller_did_dismiss(&self, main: MainThread, presentation_controller: UiPresentationController));
    optional_requirement!("presentationController(_:prepare:)" fn presentation_controller_prepare(&self, main: MainThread, presentation_controller: UiPresentationController, adaptive_presentation_controller: UiPresentationController));
    optional_requirement!("presentationControllerShouldDismiss(_:)" fn presentation_controller_should_dismiss(&self, main: MainThread, presentation_controller: UiPresentationController) -> bool);
    optional_requirement!("presentationController(_:viewControllerForAdaptivePresentationStyle:)" fn presentation_controller_view_controller_for_adaptive_presentation_style(&self, main: MainThread, controller: UiPresentationController, style: UiModalPresentationStyle) -> Option<UiViewController>);
    optional_requirement!("presentationControllerWillDismiss(_:)" fn presentation_controller_will_dismiss(&self, main: MainThread, presentation_controller: UiPresentationController));
    optional_requirement!("presentationController(_:willPresentWithAdaptiveStyle:transitionCoordinator:)" fn presentation_controller_will_present_with_adaptive_style_transition_coordinator(&self, main: MainThread, presentation_controller: UiPresentationController, style: UiModalPresentationStyle, transition_coordinator: Option<AnyUiViewControllerTransitionCoordinator>));
    optional_requirement!("sheetPresentationControllerDidChangeSelectedDetentIdentifier(_:)" fn sheet_presentation_controller_did_change_selected_detent_identifier(&self, main: MainThread, sheet_presentation_controller: UiSheetPresentationController));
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

impl UiSheetPresentationControllerDetent {
    /// `UIKit.UISheetPresentationController.Detent.medium()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "medium()"))]
    pub fn medium(main: MainThread) -> UiSheetPresentationControllerDetent {
        main.never()
    }

    /// `UIKit.UISheetPresentationController.Detent.large()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "large()"))]
    pub fn large(main: MainThread) -> UiSheetPresentationControllerDetent {
        main.never()
    }

    /// `UIKit.UISheetPresentationController.Detent.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> UiSheetPresentationControllerDetentIdentifier {
        match self.absent {}
    }

    /// `UIKit.UISheetPresentationController.Detent.backgroundEffect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundEffect", available = "iOS 26.1")
    )]
    pub fn background_effect(&self, since: SinceIos26_1) -> Option<UiVisualEffect> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UISheetPresentationController.Detent.backgroundEffect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundEffect", set, available = "iOS 26.1")
    )]
    pub fn set_background_effect(&self, since: SinceIos26_1, value: Option<&UiVisualEffect>) {
        let _ = (since, value);
        match self.absent {}
    }
}
