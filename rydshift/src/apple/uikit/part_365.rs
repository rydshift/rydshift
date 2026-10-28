// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewControllerTransition {
    /// `UIKit.UIViewController.Transition.zoom(options:sourceViewProvider:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "zoom(options:sourceViewProvider:)",
            callback = "main"
        )
    )]
    pub fn zoom_options_source_view_provider(
        main: MainThread,
        options: Option<&UiViewControllerTransitionZoomOptions>,
        source_view_provider: Box<
            dyn FnMut(UiViewControllerTransitionZoomSourceViewProviderContext) -> Option<UiView>,
        >,
    ) -> UiViewControllerTransition {
        let _ = (options, source_view_provider);
        main.never()
    }

    /// `UIKit.UIViewController.Transition.zoom(options:sourceBarButtonItemProvider:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "zoom(options:sourceBarButtonItemProvider:)",
            available = "iOS 26.0, macCatalyst 26.0",
            callback = "main"
        )
    )]
    pub fn zoom_options_source_bar_button_item_provider(
        main: MainThread,
        since: SinceIos26_0Catalyst26_0,
        options: Option<&UiViewControllerTransitionZoomOptions>,
        source_bar_button_item_provider: Box<
            dyn FnMut(
                UiViewControllerTransitionZoomSourceViewProviderContext,
            ) -> Option<UiBarButtonItem>,
        >,
    ) -> UiViewControllerTransition {
        let _ = (since, options, source_bar_button_item_provider);
        main.never()
    }

    /// `UIKit.UIViewController.Transition.coverVertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "coverVertical"))]
    pub fn cover_vertical(main: MainThread) -> UiViewControllerTransition {
        main.never()
    }

    /// `UIKit.UIViewController.Transition.flipHorizontal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "flipHorizontal"))]
    pub fn flip_horizontal(main: MainThread) -> UiViewControllerTransition {
        main.never()
    }

    /// `UIKit.UIViewController.Transition.crossDissolve`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "crossDissolve"))]
    pub fn cross_dissolve(main: MainThread) -> UiViewControllerTransition {
        main.never()
    }

    /// `UIKit.UIViewController.Transition.partialCurl`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "partialCurl"))]
    pub fn partial_curl(main: MainThread) -> UiViewControllerTransition {
        main.never()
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
