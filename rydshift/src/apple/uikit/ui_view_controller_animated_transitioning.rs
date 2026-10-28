// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIViewControllerInteractiveTransitioning`, which a type conforms to through an adapter: `AnyUiViewControllerInteractiveTransitioning::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIViewControllerInteractiveTransitioning")
)]
pub trait UiViewControllerInteractiveTransitioning: Sized + 'static {
    /// `UIKit.UIViewControllerInteractiveTransitioning.startInteractiveTransition(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "startInteractiveTransition(_:)")
    )]
    fn start_interactive_transition(
        &self,
        main: MainThread,
        transition_context: AnyUiViewControllerContextTransitioning,
    );
}

/// `any UIKit.UIViewControllerPreviewing`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIViewControllerPreviewing", main_actor)
)]
pub struct AnyUiViewControllerPreviewing {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiViewControllerPreviewing {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiViewControllerPreviewing {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiViewControllerPreviewing) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UIViewControllerPreviewingDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIViewControllerPreviewingDelegate", main_actor)
)]
pub struct AnyUiViewControllerPreviewingDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiViewControllerPreviewingDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiViewControllerPreviewingDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiViewControllerPreviewingDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UIViewControllerRestoration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIViewControllerRestoration", main_actor)
)]
pub struct AnyUiViewControllerRestoration {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiViewControllerRestoration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiViewControllerRestoration {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiViewControllerRestoration) -> bool {
        let _ = other;
        match self.absent {}
    }
}
