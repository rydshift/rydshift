// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIViewController.Transition.ZoomOptions.AlignmentRectContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "UIKit.UIViewController.Transition.ZoomOptions.AlignmentRectContext",
        main_actor
    )
)]
pub struct UiViewControllerTransitionZoomOptionsAlignmentRectContext {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiViewControllerTransitionZoomOptionsAlignmentRectContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiViewControllerTransitionZoomOptionsAlignmentRectContext {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIViewController.Transition.ZoomOptions.AlignmentRectContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(
        object: &NsObject,
    ) -> Option<UiViewControllerTransitionZoomOptionsAlignmentRectContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(
        &self,
        other: &UiViewControllerTransitionZoomOptionsAlignmentRectContext,
    ) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiViewControllerTransitionZoomOptionsAlignmentRectContext {
    /// `UIKit.UIViewController.Transition.ZoomOptions.AlignmentRectContext.sourceView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceView"))]
    pub fn source_view(&self) -> UiView {
        match self.absent {}
    }

    /// `UIKit.UIViewController.Transition.ZoomOptions.AlignmentRectContext.zoomedViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zoomedViewController"))]
    pub fn zoomed_view_controller(&self) -> UiViewController {
        match self.absent {}
    }

    /// `UIKit.UIViewController.Transition.ZoomOptions.AlignmentRectContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiViewControllerTransitionZoomOptionsAlignmentRectContext {
        main.never()
    }
}

/// `UIKit.UIViewController.Transition.ZoomOptions.InteractionContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "UIKit.UIViewController.Transition.ZoomOptions.InteractionContext",
        main_actor
    )
)]
pub struct UiViewControllerTransitionZoomOptionsInteractionContext {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiViewControllerTransitionZoomOptionsInteractionContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiViewControllerTransitionZoomOptionsInteractionContext {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIViewController.Transition.ZoomOptions.InteractionContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(
        object: &NsObject,
    ) -> Option<UiViewControllerTransitionZoomOptionsInteractionContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(
        &self,
        other: &UiViewControllerTransitionZoomOptionsInteractionContext,
    ) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiViewControllerTransitionZoomOptionsInteractionContext {
    /// `UIKit.UIViewController.Transition.ZoomOptions.InteractionContext.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location"))]
    pub fn location(&self) -> CgPoint {
        match self.absent {}
    }

    /// `UIKit.UIViewController.Transition.ZoomOptions.InteractionContext.velocity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "velocity"))]
    pub fn velocity(&self) -> CgVector {
        match self.absent {}
    }

    /// `UIKit.UIViewController.Transition.ZoomOptions.InteractionContext.willBegin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "willBegin"))]
    pub fn will_begin(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIViewController.Transition.ZoomOptions.InteractionContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiViewControllerTransitionZoomOptionsInteractionContext {
        main.never()
    }
}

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

    /// `UIKit.UIViewController.Transition.ZoomSourceViewProviderContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiViewControllerTransitionZoomSourceViewProviderContext {
        main.never()
    }
}
