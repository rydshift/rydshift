// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIAdaptivePresentationControllerDelegate`, which a type conforms to through an adapter: `AnyUiAdaptivePresentationControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIAdaptivePresentationControllerDelegate")
)]
pub trait UiAdaptivePresentationControllerDelegate: Sized + 'static {
    /// `UIKit.UIAdaptivePresentationControllerDelegate.adaptivePresentationStyle(for:)`.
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

    /// `UIKit.UIAdaptivePresentationControllerDelegate.adaptivePresentationStyle(for:traitCollection:)`.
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

    /// `UIKit.UIAdaptivePresentationControllerDelegate.presentationControllerDidAttemptToDismiss(_:)`.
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

    /// `UIKit.UIAdaptivePresentationControllerDelegate.presentationControllerDidDismiss(_:)`.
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

    /// `UIKit.UIAdaptivePresentationControllerDelegate.presentationController(_:prepare:)`.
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

    /// `UIKit.UIAdaptivePresentationControllerDelegate.presentationControllerShouldDismiss(_:)`.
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

    /// `UIKit.UIAdaptivePresentationControllerDelegate.presentationController(_:viewControllerForAdaptivePresentationStyle:)`.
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

    /// `UIKit.UIAdaptivePresentationControllerDelegate.presentationControllerWillDismiss(_:)`.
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

    /// `UIKit.UIAdaptivePresentationControllerDelegate.presentationController(_:willPresentWithAdaptiveStyle:transitionCoordinator:)`.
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
}

/// `UIKit.UIAlertAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIAlertAction", main_actor)
)]
pub struct UiAlertAction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiAlertAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiAlertAction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIAlertAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiAlertAction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiAlertAction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiAlertAction {
    /// `UIKit.UIAlertAction.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIAlertAction.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> UiAlertActionStyle {
        match self.absent {}
    }

    /// `UIKit.UIAlertAction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIAlertAction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAlertAction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiAlertAction {
        main.never()
    }

    /// `UIKit.UIAlertAction.accessibilityIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityIdentifier"))]
    pub fn accessibility_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIAlertAction.accessibilityIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityIdentifier", set)
    )]
    pub fn set_accessibility_identifier(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UIAlertAction.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIAlertAction.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiAlertActionStyle(pub isize);
