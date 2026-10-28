// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIViewController.Transition.ZoomSourceViewProviderContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "UIKit.UIViewController.Transition.ZoomSourceViewProviderContext",
        main_actor
    )
)]
pub struct UiViewControllerTransitionZoomSourceViewProviderContext {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiViewControllerTransitionZoomSourceViewProviderContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiViewControllerTransitionZoomSourceViewProviderContext {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIViewController.Transition.ZoomSourceViewProviderContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(
        object: &NsObject,
    ) -> Option<UiViewControllerTransitionZoomSourceViewProviderContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(
        &self,
        other: &UiViewControllerTransitionZoomSourceViewProviderContext,
    ) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiViewControllerTransitionZoomSourceViewProviderContext {
    /// `UIKit.UIViewController.Transition.ZoomSourceViewProviderContext.sourceViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceViewController"))]
    pub fn source_view_controller(&self) -> UiViewController {
        match self.absent {}
    }

    /// `UIKit.UIViewController.Transition.ZoomSourceViewProviderContext.zoomedViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zoomedViewController"))]
    pub fn zoomed_view_controller(&self) -> UiViewController {
        match self.absent {}
    }
}

/// `any UIKit.UIViewControllerTransitioningDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIViewControllerTransitioningDelegate", main_actor)
)]
pub struct AnyUiViewControllerTransitioningDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiViewControllerTransitioningDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiViewControllerTransitioningDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiViewControllerTransitioningDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiViewControllerTransitioningDelegate {
    /// An object that conforms to `UIKit.UIViewControllerTransitioningDelegate` by `value`'s impl of `UiViewControllerTransitioningDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiViewControllerTransitioningDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiViewControllerTransitioningDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIViewControllerTransitioningDelegate`, which a type conforms to through an adapter: `AnyUiViewControllerTransitioningDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIViewControllerTransitioningDelegate")
)]
pub trait UiViewControllerTransitioningDelegate: Sized + 'static {
    optional_requirement!("animationController(forDismissed:)" fn animation_controller_for_dismissed(&self, main: MainThread, dismissed: UiViewController) -> Option<AnyUiViewControllerAnimatedTransitioning>);
    optional_requirement!("animationController(forPresented:presenting:source:)" fn animation_controller_for_presented_presenting_source(&self, main: MainThread, presented: UiViewController, presenting: UiViewController, source: UiViewController) -> Option<AnyUiViewControllerAnimatedTransitioning>);
    optional_requirement!("interactionControllerForDismissal(using:)" fn interaction_controller_for_dismissal(&self, main: MainThread, animator: AnyUiViewControllerAnimatedTransitioning) -> Option<AnyUiViewControllerInteractiveTransitioning>);
    optional_requirement!("interactionControllerForPresentation(using:)" fn interaction_controller_for_presentation(&self, main: MainThread, animator: AnyUiViewControllerAnimatedTransitioning) -> Option<AnyUiViewControllerInteractiveTransitioning>);
    optional_requirement!("presentationController(forPresented:presenting:source:)" fn presentation_controller(&self, main: MainThread, presented: UiViewController, presenting: Option<UiViewController>, source: UiViewController) -> Option<UiPresentationController>);
}

/// `any UIKit.UIViewImplicitlyAnimating`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIViewImplicitlyAnimating", main_actor)
)]
pub struct AnyUiViewImplicitlyAnimating {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiViewImplicitlyAnimating {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiViewImplicitlyAnimating {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiViewImplicitlyAnimating) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIView.Invalidations.Configuration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIView.Invalidations.Configuration")
)]
pub struct UiViewInvalidationsConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for UiViewInvalidationsConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiViewInvalidationsConfiguration {
    /// `UIKit.UIView.Invalidations.Configuration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> UiViewInvalidationsConfiguration {
        main.never()
    }

    /// `UIKit.UIView.Invalidations.Configuration.invalidate(view:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidate(view:)", main_actor)
    )]
    pub fn invalidate(&self, main: MainThread, view: &UiView) {
        let _ = view;
        main.never()
    }
}

/// `UIKit.UIView.Invalidations.Constraints`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIView.Invalidations.Constraints")
)]
pub struct UiViewInvalidationsConstraints {
    pub(crate) absent: Absent,
}

impl Clone for UiViewInvalidationsConstraints {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
