// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiDocumentBrowserTransitionController {
    /// `UIKit.UIDocumentBrowserTransitionController.loadingProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "loadingProgress"))]
    pub fn loading_progress(&self) -> Option<Progress> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentBrowserTransitionController.loadingProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "loadingProgress", set))]
    pub fn set_loading_progress(&self, value: Option<&Progress>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserTransitionController.targetView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "targetView"))]
    pub fn target_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentBrowserTransitionController.targetView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "targetView", set))]
    pub fn set_target_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserTransitionController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiDocumentBrowserTransitionController {
        main.never()
    }

    /// `UIKit.UIDocumentBrowserTransitionController.transitionDuration(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "transitionDuration(using:)"))]
    pub fn transition_duration(
        &self,
        transition_context: Option<&AnyUiViewControllerContextTransitioning>,
    ) -> f64 {
        let _ = transition_context;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserTransitionController.animateTransition(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "animateTransition(using:)"))]
    pub fn animate_transition(&self, transition_context: &AnyUiViewControllerContextTransitioning) {
        let _ = transition_context;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserTransitionController.interruptibleAnimator(using:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "interruptibleAnimator(using:)")
    )]
    pub fn interruptible_animator(
        &self,
        transition_context: &AnyUiViewControllerContextTransitioning,
    ) -> AnyUiViewImplicitlyAnimating {
        let _ = transition_context;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserTransitionController.animationEnded(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "animationEnded(_:)"))]
    pub fn animation_ended(&self, transition_completed: bool) {
        let _ = transition_completed;
        match self.absent {}
    }
}

/// `UIKit.UIDocumentBrowserViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDocumentBrowserViewController", main_actor)
)]
pub struct UiDocumentBrowserViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDocumentBrowserViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDocumentBrowserViewController {
    /// The value as a `UIKit.UIViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view_controller(&self) -> UiViewController {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDocumentBrowserViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDocumentBrowserViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDocumentBrowserViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDocumentBrowserViewController {
    /// `UIKit.UIDocumentBrowserViewController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiDocumentBrowserViewControllerDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentBrowserViewController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiDocumentBrowserViewControllerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserViewController.allowsDocumentCreation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsDocumentCreation"))]
    pub fn allows_document_creation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentBrowserViewController.allowsDocumentCreation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDocumentCreation", set)
    )]
    pub fn set_allows_document_creation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserViewController.activeDocumentCreationIntent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "activeDocumentCreationIntent")
    )]
    pub fn active_document_creation_intent(&self) -> Option<UiDocumentCreationIntent> {
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserViewController.allowsPickingMultipleItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsPickingMultipleItems")
    )]
    pub fn allows_picking_multiple_items(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentBrowserViewController.allowsPickingMultipleItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsPickingMultipleItems", set)
    )]
    pub fn set_allows_picking_multiple_items(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserViewController.shouldShowFileExtensions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shouldShowFileExtensions"))]
    pub fn should_show_file_extensions(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentBrowserViewController.shouldShowFileExtensions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shouldShowFileExtensions", set)
    )]
    pub fn set_should_show_file_extensions(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserViewController.additionalLeadingNavigationBarButtonItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "additionalLeadingNavigationBarButtonItems")
    )]
    pub fn additional_leading_navigation_bar_button_items(&self) -> Vec<UiBarButtonItem> {
        match self.absent {}
    }
}
