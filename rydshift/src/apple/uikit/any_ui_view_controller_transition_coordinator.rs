// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UIViewControllerTransitionCoordinator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIViewControllerTransitionCoordinator", main_actor)
)]
pub struct AnyUiViewControllerTransitionCoordinator {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiViewControllerTransitionCoordinator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiViewControllerTransitionCoordinator {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiViewControllerTransitionCoordinator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UIViewControllerTransitionCoordinatorContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        protocol = "UIKit.UIViewControllerTransitionCoordinatorContext",
        main_actor
    )
)]
pub struct AnyUiViewControllerTransitionCoordinatorContext {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiViewControllerTransitionCoordinatorContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiViewControllerTransitionCoordinatorContext {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiViewControllerTransitionCoordinatorContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIViewController.Transition.ZoomOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIViewController.Transition.ZoomOptions", main_actor)
)]
pub struct UiViewControllerTransitionZoomOptions {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiViewControllerTransitionZoomOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiViewControllerTransitionZoomOptions {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIViewController.Transition.ZoomOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiViewControllerTransitionZoomOptions> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiViewControllerTransitionZoomOptions) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiViewControllerTransitionZoomOptions {
    /// `UIKit.UIViewController.Transition.ZoomOptions.dimmingColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dimmingColor"))]
    pub fn dimming_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.Transition.ZoomOptions.dimmingColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dimmingColor", set))]
    pub fn set_dimming_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.Transition.ZoomOptions.dimmingVisualEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dimmingVisualEffect"))]
    pub fn dimming_visual_effect(&self) -> Option<UiBlurEffect> {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.Transition.ZoomOptions.dimmingVisualEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dimmingVisualEffect", set))]
    pub fn set_dimming_visual_effect(&self, value: Option<&UiBlurEffect>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.Transition.ZoomOptions.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiViewControllerTransitionZoomOptions {
        main.never()
    }
}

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
