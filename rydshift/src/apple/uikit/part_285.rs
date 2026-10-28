// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPopoverPresentationController {
    /// `UIKit.UIPopoverPresentationController.sourceItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceItem"))]
    pub fn source_item(&self) -> Option<AnyUiPopoverPresentationControllerSourceItem> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPopoverPresentationController.sourceItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceItem", set))]
    pub fn set_source_item(&self, value: Option<&AnyUiPopoverPresentationControllerSourceItem>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPopoverPresentationController.arrowDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arrowDirection"))]
    pub fn arrow_direction(&self) -> UiPopoverArrowDirection {
        match self.absent {}
    }

    /// `UIKit.UIPopoverPresentationController.passthroughViews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "passthroughViews"))]
    pub fn passthrough_views(&self) -> Option<Vec<UiView>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPopoverPresentationController.passthroughViews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "passthroughViews", set))]
    pub fn set_passthrough_views(&self, value: Option<&[&UiView]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPopoverPresentationController.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPopoverPresentationController.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPopoverPresentationController.popoverLayoutMargins`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "popoverLayoutMargins"))]
    pub fn popover_layout_margins(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UIPopoverPresentationController.popoverLayoutMargins`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "popoverLayoutMargins", set))]
    pub fn set_popover_layout_margins(&self, value: UiEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPopoverPresentationController.adaptiveSheetPresentationController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "adaptiveSheetPresentationController")
    )]
    pub fn adaptive_sheet_presentation_controller(&self) -> UiSheetPresentationController {
        match self.absent {}
    }
}

impl UiPopoverPresentationController {
    /// `UIKit.UIPopoverPresentationController.init(presentedViewController:presenting:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(presentedViewController:presenting:)")
    )]
    pub fn with_presented_view_controller_presenting(
        main: MainThread,
        presented_view_controller: &UiViewController,
        presenting_view_controller: Option<&UiViewController>,
    ) -> UiPopoverPresentationController {
        let _ = (presented_view_controller, presenting_view_controller);
        main.never()
    }
}

/// `any UIKit.UIPopoverPresentationControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPopoverPresentationControllerDelegate", main_actor)
)]
pub struct AnyUiPopoverPresentationControllerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiPopoverPresentationControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiPopoverPresentationControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPopoverPresentationControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiPopoverPresentationControllerDelegate {
    /// An object that conforms to `UIKit.UIPopoverPresentationControllerDelegate` by `value`'s impl of `UiPopoverPresentationControllerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiPopoverPresentationControllerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiPopoverPresentationControllerDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIPopoverPresentationControllerDelegate`, which a type conforms to through an adapter: `AnyUiPopoverPresentationControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIPopoverPresentationControllerDelegate")
)]
pub trait UiPopoverPresentationControllerDelegate: Sized + 'static {
    optional_requirement!("adaptivePresentationStyle(for:)" fn adaptive_presentation_style_for(&self, main: MainThread, controller: UiPresentationController) -> UiModalPresentationStyle);
    optional_requirement!("adaptivePresentationStyle(for:traitCollection:)" fn adaptive_presentation_style_for_trait_collection(&self, main: MainThread, controller: UiPresentationController, trait_collection: UiTraitCollection) -> UiModalPresentationStyle);
    optional_requirement!("prepareForPopoverPresentation(_:)" fn prepare_for_popover_presentation(&self, main: MainThread, popover_presentation_controller: UiPopoverPresentationController));
    optional_requirement!("presentationControllerDidAttemptToDismiss(_:)" fn presentation_controller_did_attempt_to_dismiss(&self, main: MainThread, presentation_controller: UiPresentationController));
    optional_requirement!("presentationControllerDidDismiss(_:)" fn presentation_controller_did_dismiss(&self, main: MainThread, presentation_controller: UiPresentationController));
    optional_requirement!("presentationController(_:prepare:)" fn presentation_controller_prepare(&self, main: MainThread, presentation_controller: UiPresentationController, adaptive_presentation_controller: UiPresentationController));
    optional_requirement!("presentationControllerShouldDismiss(_:)" fn presentation_controller_should_dismiss(&self, main: MainThread, presentation_controller: UiPresentationController) -> bool);
    optional_requirement!("presentationController(_:viewControllerForAdaptivePresentationStyle:)" fn presentation_controller_view_controller_for_adaptive_presentation_style(&self, main: MainThread, controller: UiPresentationController, style: UiModalPresentationStyle) -> Option<UiViewController>);
    optional_requirement!("presentationControllerWillDismiss(_:)" fn presentation_controller_will_dismiss(&self, main: MainThread, presentation_controller: UiPresentationController));
    optional_requirement!("presentationController(_:willPresentWithAdaptiveStyle:transitionCoordinator:)" fn presentation_controller_will_present_with_adaptive_style_transition_coordinator(&self, main: MainThread, presentation_controller: UiPresentationController, style: UiModalPresentationStyle, transition_coordinator: Option<AnyUiViewControllerTransitionCoordinator>));
}

/// `any UIKit.UIPopoverPresentationControllerSourceItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPopoverPresentationControllerSourceItem")
)]
pub struct AnyUiPopoverPresentationControllerSourceItem {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiPopoverPresentationControllerSourceItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiPopoverPresentationControllerSourceItem {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPopoverPresentationControllerSourceItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
