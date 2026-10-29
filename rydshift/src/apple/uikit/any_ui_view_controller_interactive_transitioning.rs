// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIViewController.Transition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIViewController.Transition", main_actor)
)]
pub struct UiViewControllerTransition {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiViewControllerTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiViewControllerTransition {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIViewController.Transition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiViewControllerTransition> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiViewControllerTransition) -> bool {
        let _ = other;
        match self.absent {}
    }
}
