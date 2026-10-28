// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewKeyframeAnimationOptions {
    /// `UIKit.UIView.KeyframeAnimationOptions.layoutSubviews`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "layoutSubviews", main_actor)
    )]
    pub fn layout_subviews(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.KeyframeAnimationOptions.allowUserInteraction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allowUserInteraction", main_actor)
    )]
    pub fn allow_user_interaction(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.KeyframeAnimationOptions.beginFromCurrentState`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "beginFromCurrentState", main_actor)
    )]
    pub fn begin_from_current_state(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.KeyframeAnimationOptions.repeat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "repeat", main_actor))]
    pub fn repeat(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.KeyframeAnimationOptions.autoreverse`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "autoreverse", main_actor)
    )]
    pub fn autoreverse(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.KeyframeAnimationOptions.overrideInheritedDuration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "overrideInheritedDuration", main_actor)
    )]
    pub fn override_inherited_duration(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.KeyframeAnimationOptions.overrideInheritedOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "overrideInheritedOptions", main_actor)
    )]
    pub fn override_inherited_options(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.KeyframeAnimationOptions.calculationModeLinear`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "calculationModeLinear", main_actor)
    )]
    pub fn calculation_mode_linear(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.KeyframeAnimationOptions.calculationModeDiscrete`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "calculationModeDiscrete", main_actor)
    )]
    pub fn calculation_mode_discrete(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.KeyframeAnimationOptions.calculationModePaced`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "calculationModePaced", main_actor)
    )]
    pub fn calculation_mode_paced(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }
}

impl UiViewKeyframeAnimationOptions {
    /// `UIKit.UIView.KeyframeAnimationOptions.calculationModeCubic`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "calculationModeCubic", main_actor)
    )]
    pub fn calculation_mode_cubic(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.KeyframeAnimationOptions.calculationModeCubicPaced`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "calculationModeCubicPaced", main_actor)
    )]
    pub fn calculation_mode_cubic_paced(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }
}

/// `UIKit.UIViewPrintFormatter`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIViewPrintFormatter"))]
pub struct UiViewPrintFormatter {
    pub(crate) absent: Absent,
}

impl Clone for UiViewPrintFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiViewPrintFormatter {
    /// The value as a `UIKit.UIPrintFormatter`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_print_formatter(&self) -> UiPrintFormatter {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIViewPrintFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiViewPrintFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiViewPrintFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiViewPrintFormatter {
    /// `UIKit.UIViewPrintFormatter.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> UiView {
        match self.absent {}
    }

    /// `UIKit.UIViewPrintFormatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiViewPrintFormatter {
        platform.never()
    }
}

/// `UIKit.UIViewPropertyAnimator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIViewPropertyAnimator", main_actor)
)]
pub struct UiViewPropertyAnimator {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiViewPropertyAnimator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiViewPropertyAnimator {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIViewPropertyAnimator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiViewPropertyAnimator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiViewPropertyAnimator) -> bool {
        let _ = other;
        match self.absent {}
    }
}
