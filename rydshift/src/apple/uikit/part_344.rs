// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSearchController {
    /// `UIKit.UISearchController.automaticallyShowsCancelButton`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyShowsCancelButton")
    )]
    pub fn automatically_shows_cancel_button(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchController.automaticallyShowsCancelButton`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyShowsCancelButton", set)
    )]
    pub fn set_automatically_shows_cancel_button(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchController.scopeBarActivation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scopeBarActivation"))]
    pub fn scope_bar_activation(&self) -> UiSearchControllerScopeBarActivation {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchController.scopeBarActivation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scopeBarActivation", set))]
    pub fn set_scope_bar_activation(&self, value: UiSearchControllerScopeBarActivation) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchController.searchSuggestions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchSuggestions"))]
    pub fn search_suggestions(&self) -> Option<Vec<AnyUiSearchSuggestion>> {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchController.searchSuggestions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchSuggestions", set))]
    pub fn set_search_suggestions(&self, value: Option<&[&AnyUiSearchSuggestion]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchController.ignoresSearchSuggestionsForSearchBarPlacementStacked`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "ignoresSearchSuggestionsForSearchBarPlacementStacked")
    )]
    pub fn ignores_search_suggestions_for_search_bar_placement_stacked(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchController.ignoresSearchSuggestionsForSearchBarPlacementStacked`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "ignoresSearchSuggestionsForSearchBarPlacementStacked",
            set
        )
    )]
    pub fn set_ignores_search_suggestions_for_search_bar_placement_stacked(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSearchController {
        main.never()
    }

    /// `UIKit.UISearchController.transitionDuration(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "transitionDuration(using:)"))]
    pub fn transition_duration(
        &self,
        transition_context: Option<&AnyUiViewControllerContextTransitioning>,
    ) -> f64 {
        let _ = transition_context;
        match self.absent {}
    }
}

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
