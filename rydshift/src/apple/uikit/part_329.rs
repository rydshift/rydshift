// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSearchController {
    /// `UIKit.UISearchController.animateTransition(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "animateTransition(using:)"))]
    pub fn animate_transition(&self, transition_context: &AnyUiViewControllerContextTransitioning) {
        let _ = transition_context;
        match self.absent {}
    }

    /// `UIKit.UISearchController.interruptibleAnimator(using:)`.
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

    /// `UIKit.UISearchController.animationEnded(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "animationEnded(_:)"))]
    pub fn animation_ended(&self, transition_completed: bool) {
        let _ = transition_completed;
        match self.absent {}
    }

    /// `UIKit.UISearchController.animationController(forPresented:presenting:source:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "animationController(forPresented:presenting:source:)")
    )]
    pub fn animation_controller_for_presented_presenting_source(
        &self,
        presented: &UiViewController,
        presenting: &UiViewController,
        source: &UiViewController,
    ) -> Option<AnyUiViewControllerAnimatedTransitioning> {
        let _ = (presented, presenting, source);
        match self.absent {}
    }

    /// `UIKit.UISearchController.animationController(forDismissed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "animationController(forDismissed:)")
    )]
    pub fn animation_controller_for_dismissed(
        &self,
        dismissed: &UiViewController,
    ) -> Option<AnyUiViewControllerAnimatedTransitioning> {
        let _ = dismissed;
        match self.absent {}
    }

    /// `UIKit.UISearchController.interactionControllerForPresentation(using:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "interactionControllerForPresentation(using:)")
    )]
    pub fn interaction_controller_for_presentation(
        &self,
        animator: &AnyUiViewControllerAnimatedTransitioning,
    ) -> Option<AnyUiViewControllerInteractiveTransitioning> {
        let _ = animator;
        match self.absent {}
    }

    /// `UIKit.UISearchController.interactionControllerForDismissal(using:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "interactionControllerForDismissal(using:)")
    )]
    pub fn interaction_controller_for_dismissal(
        &self,
        animator: &AnyUiViewControllerAnimatedTransitioning,
    ) -> Option<AnyUiViewControllerInteractiveTransitioning> {
        let _ = animator;
        match self.absent {}
    }

    /// `UIKit.UISearchController.presentationController(forPresented:presenting:source:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentationController(forPresented:presenting:source:)")
    )]
    pub fn presentation_controller(
        &self,
        presented: &UiViewController,
        presenting: Option<&UiViewController>,
        source: &UiViewController,
    ) -> Option<UiPresentationController> {
        let _ = (presented, presenting, source);
        match self.absent {}
    }
}

/// `any UIKit.UISearchControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UISearchControllerDelegate", main_actor)
)]
pub struct AnyUiSearchControllerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiSearchControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiSearchControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiSearchControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiSearchControllerDelegate {
    /// An object that conforms to `UIKit.UISearchControllerDelegate` by `value`'s impl of `UiSearchControllerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiSearchControllerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiSearchControllerDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UISearchControllerDelegate`, which a type conforms to through an adapter: `AnyUiSearchControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UISearchControllerDelegate")
)]
pub trait UiSearchControllerDelegate: Sized + 'static {
    optional_requirement!("didDismissSearchController(_:)" fn did_dismiss_search_controller(&self, main: MainThread, search_controller: UiSearchController));
    optional_requirement!("didPresentSearchController(_:)" fn did_present_search_controller(&self, main: MainThread, search_controller: UiSearchController));
    optional_requirement!("presentSearchController(_:)" fn present_search_controller(&self, main: MainThread, search_controller: UiSearchController));
    optional_requirement!("searchController(_:didChangeFrom:)" fn search_controller_did_change_from(&self, main: MainThread, search_controller: UiSearchController, previous_placement: UiNavigationItemSearchBarPlacement));
    optional_requirement!("searchController(_:willChangeTo:)" fn search_controller_will_change_to(&self, main: MainThread, search_controller: UiSearchController, new_placement: UiNavigationItemSearchBarPlacement));
    optional_requirement!("willDismissSearchController(_:)" fn will_dismiss_search_controller(&self, main: MainThread, search_controller: UiSearchController));
    optional_requirement!("willPresentSearchController(_:)" fn will_present_search_controller(&self, main: MainThread, search_controller: UiSearchController));
}

/// `UIKit.UISearchController.ScopeBarActivation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UISearchController.ScopeBarActivation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiSearchControllerScopeBarActivation(pub isize);

impl UiSearchControllerScopeBarActivation {
    /// `UIKit.UISearchController.ScopeBarActivation.automatic`.
    pub const AUTOMATIC: UiSearchControllerScopeBarActivation =
        UiSearchControllerScopeBarActivation(0);

    /// `UIKit.UISearchController.ScopeBarActivation.manual`.
    pub const MANUAL: UiSearchControllerScopeBarActivation =
        UiSearchControllerScopeBarActivation(1);

    /// `UIKit.UISearchController.ScopeBarActivation.onTextEntry`.
    pub const ON_TEXT_ENTRY: UiSearchControllerScopeBarActivation =
        UiSearchControllerScopeBarActivation(2);

    /// `UIKit.UISearchController.ScopeBarActivation.onSearchActivation`.
    pub const ON_SEARCH_ACTIVATION: UiSearchControllerScopeBarActivation =
        UiSearchControllerScopeBarActivation(3);
}
