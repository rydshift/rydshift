// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewKeyframeAnimationOptions {
    /// `UIKit.UIView.KeyframeAnimationOptions.layoutSubviews`.
    pub const LAYOUT_SUBVIEWS: UiViewKeyframeAnimationOptions = UiViewKeyframeAnimationOptions(1);

    /// `UIKit.UIView.KeyframeAnimationOptions.allowUserInteraction`.
    pub const ALLOW_USER_INTERACTION: UiViewKeyframeAnimationOptions =
        UiViewKeyframeAnimationOptions(2);

    /// `UIKit.UIView.KeyframeAnimationOptions.beginFromCurrentState`.
    pub const BEGIN_FROM_CURRENT_STATE: UiViewKeyframeAnimationOptions =
        UiViewKeyframeAnimationOptions(4);

    /// `UIKit.UIView.KeyframeAnimationOptions.repeat`.
    pub const REPEAT: UiViewKeyframeAnimationOptions = UiViewKeyframeAnimationOptions(8);

    /// `UIKit.UIView.KeyframeAnimationOptions.autoreverse`.
    pub const AUTOREVERSE: UiViewKeyframeAnimationOptions = UiViewKeyframeAnimationOptions(16);

    /// `UIKit.UIView.KeyframeAnimationOptions.overrideInheritedDuration`.
    pub const OVERRIDE_INHERITED_DURATION: UiViewKeyframeAnimationOptions =
        UiViewKeyframeAnimationOptions(32);

    /// `UIKit.UIView.KeyframeAnimationOptions.overrideInheritedOptions`.
    pub const OVERRIDE_INHERITED_OPTIONS: UiViewKeyframeAnimationOptions =
        UiViewKeyframeAnimationOptions(512);

    /// `UIKit.UIView.KeyframeAnimationOptions.calculationModeLinear`.
    pub const CALCULATION_MODE_LINEAR: UiViewKeyframeAnimationOptions =
        UiViewKeyframeAnimationOptions(0);

    /// `UIKit.UIView.KeyframeAnimationOptions.calculationModeDiscrete`.
    pub const CALCULATION_MODE_DISCRETE: UiViewKeyframeAnimationOptions =
        UiViewKeyframeAnimationOptions(1024);

    /// `UIKit.UIView.KeyframeAnimationOptions.calculationModePaced`.
    pub const CALCULATION_MODE_PACED: UiViewKeyframeAnimationOptions =
        UiViewKeyframeAnimationOptions(2048);

    /// `UIKit.UIView.KeyframeAnimationOptions.calculationModeCubic`.
    pub const CALCULATION_MODE_CUBIC: UiViewKeyframeAnimationOptions =
        UiViewKeyframeAnimationOptions(3072);

    /// `UIKit.UIView.KeyframeAnimationOptions.calculationModeCubicPaced`.
    pub const CALCULATION_MODE_CUBIC_PACED: UiViewKeyframeAnimationOptions =
        UiViewKeyframeAnimationOptions(4096);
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

impl UiViewPropertyAnimator {
    /// `UIKit.UIViewPropertyAnimator.timingParameters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timingParameters"))]
    pub fn timing_parameters(&self) -> Option<AnyUiTimingCurveProvider> {
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.duration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.delay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delay"))]
    pub fn delay(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.isUserInteractionEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isUserInteractionEnabled"))]
    pub fn is_user_interaction_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewPropertyAnimator.isUserInteractionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isUserInteractionEnabled", set)
    )]
    pub fn set_is_user_interaction_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.isManualHitTestingEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isManualHitTestingEnabled"))]
    pub fn is_manual_hit_testing_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewPropertyAnimator.isManualHitTestingEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isManualHitTestingEnabled", set)
    )]
    pub fn set_is_manual_hit_testing_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.isInterruptible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isInterruptible"))]
    pub fn is_interruptible(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewPropertyAnimator.isInterruptible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isInterruptible", set))]
    pub fn set_is_interruptible(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.scrubsLinearly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrubsLinearly"))]
    pub fn scrubs_linearly(&self) -> bool {
        match self.absent {}
    }
}
