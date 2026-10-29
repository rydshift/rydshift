// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewController {
    /// `UIKit.UIViewController.focusItemContainer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusItemContainer"))]
    pub fn focus_item_container(&self) -> Option<AnyUiFocusItemContainer> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.setNeedsFocusUpdate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNeedsFocusUpdate()"))]
    pub fn set_needs_focus_update(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.updateFocusIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateFocusIfNeeded()"))]
    pub fn update_focus_if_needed(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.shouldUpdateFocus(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "shouldUpdateFocus(in:)"))]
    pub fn should_update_focus(&self, context: &UiFocusUpdateContext) -> bool {
        let _ = context;
        match self.absent {}
    }

    /// `UIKit.UIViewController.didUpdateFocus(in:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didUpdateFocus(in:with:)"))]
    pub fn did_update_focus(
        &self,
        context: &UiFocusUpdateContext,
        coordinator: &UiFocusAnimationCoordinator,
    ) {
        let _ = (context, coordinator);
        match self.absent {}
    }

    /// `UIKit.UIViewController.restorationParent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "restorationParent"))]
    pub fn restoration_parent(&self) -> Option<AnyUiStateRestoring> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.traitCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitCollection"))]
    pub fn trait_collection(&self) -> UiTraitCollection {
        match self.absent {}
    }

    /// `UIKit.UIViewController.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIViewController.beginRequest(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginRequest(with:)"))]
    pub fn begin_request(&self, context: &NsExtensionContext) {
        let _ = context;
        match self.absent {}
    }
}

/// `any UIKit.UIViewControllerAnimatedTransitioning`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIViewControllerAnimatedTransitioning", main_actor)
)]
pub struct AnyUiViewControllerAnimatedTransitioning {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiViewControllerAnimatedTransitioning {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiViewControllerAnimatedTransitioning {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiViewControllerAnimatedTransitioning) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiViewControllerAnimatedTransitioning {
    /// An object that conforms to `UIKit.UIViewControllerAnimatedTransitioning` by `value`'s impl of `UiViewControllerAnimatedTransitioning`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiViewControllerAnimatedTransitioning>(
        main: MainThread,
        value: T,
    ) -> AnyUiViewControllerAnimatedTransitioning {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIViewControllerAnimatedTransitioning`, which a type conforms to through an adapter: `AnyUiViewControllerAnimatedTransitioning::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIViewControllerAnimatedTransitioning")
)]
pub trait UiViewControllerAnimatedTransitioning: Sized + 'static {
    /// `UIKit.UIViewControllerAnimatedTransitioning.animateTransition(using:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "animateTransition(using:)")
    )]
    fn animate_transition(
        &self,
        main: MainThread,
        transition_context: AnyUiViewControllerContextTransitioning,
    );

    optional_requirement!("animationEnded(_:)" fn animation_ended(&self, main: MainThread, transition_completed: bool));
    optional_requirement!("interruptibleAnimator(using:)" fn interruptible_animator(&self, main: MainThread, transition_context: AnyUiViewControllerContextTransitioning) -> AnyUiViewImplicitlyAnimating);

    /// `UIKit.UIViewControllerAnimatedTransitioning.transitionDuration(using:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "transitionDuration(using:)")
    )]
    fn transition_duration(
        &self,
        main: MainThread,
        transition_context: Option<AnyUiViewControllerContextTransitioning>,
    ) -> f64;
}

/// `any UIKit.UIViewControllerContextTransitioning`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIViewControllerContextTransitioning", main_actor)
)]
pub struct AnyUiViewControllerContextTransitioning {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiViewControllerContextTransitioning {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiViewControllerContextTransitioning {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiViewControllerContextTransitioning) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UIViewControllerInteractiveTransitioning`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        protocol = "UIKit.UIViewControllerInteractiveTransitioning",
        main_actor
    )
)]
pub struct AnyUiViewControllerInteractiveTransitioning {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiViewControllerInteractiveTransitioning {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiViewControllerInteractiveTransitioning {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiViewControllerInteractiveTransitioning) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiViewControllerInteractiveTransitioning {
    /// An object that conforms to `UIKit.UIViewControllerInteractiveTransitioning` by `value`'s impl of `UiViewControllerInteractiveTransitioning`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiViewControllerInteractiveTransitioning>(
        main: MainThread,
        value: T,
    ) -> AnyUiViewControllerInteractiveTransitioning {
        let _ = value;
        main.never()
    }
}
