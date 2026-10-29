// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewPropertyAnimator {
    /// Sets `UIKit.UIViewPropertyAnimator.scrubsLinearly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrubsLinearly", set))]
    pub fn set_scrubs_linearly(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.pausesOnCompletion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pausesOnCompletion"))]
    pub fn pauses_on_completion(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewPropertyAnimator.pausesOnCompletion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pausesOnCompletion", set))]
    pub fn set_pauses_on_completion(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.flushUpdates`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "flushUpdates", available = "iOS 26.0, macCatalyst 26.0")
    )]
    pub fn flush_updates(&self, since: SinceIos26_0Catalyst26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UIViewPropertyAnimator.flushUpdates`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "flushUpdates",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_flush_updates(&self, since: SinceIos26_0Catalyst26_0, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.init(duration:timingParameters:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(duration:timingParameters:)")
    )]
    pub fn with_duration_timing_parameters(
        main: MainThread,
        duration: f64,
        parameters: &AnyUiTimingCurveProvider,
    ) -> UiViewPropertyAnimator {
        let _ = (duration, parameters);
        main.never()
    }

    /// `UIKit.UIViewPropertyAnimator.addAnimations(_:delayFactor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addAnimations(_:delayFactor:)", callback = "main")
    )]
    pub fn add_animations_delay_factor(&self, animation: Box<dyn FnMut()>, delay_factor: f64) {
        let _ = (animation, delay_factor);
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.addAnimations(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addAnimations(_:)", callback = "main")
    )]
    pub fn add_animations(&self, animation: Box<dyn FnMut()>) {
        let _ = animation;
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.addCompletion(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addCompletion(_:)", callback = "main")
    )]
    pub fn add_completion(&self, completion: Box<dyn FnMut(UiViewAnimatingPosition)>) {
        let _ = completion;
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.continueAnimation(withTimingParameters:durationFactor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "continueAnimation(withTimingParameters:durationFactor:)")
    )]
    pub fn continue_animation(
        &self,
        parameters: Option<&AnyUiTimingCurveProvider>,
        duration_factor: f64,
    ) {
        let _ = (parameters, duration_factor);
        match self.absent {}
    }
}

impl UiViewPropertyAnimator {
    /// `UIKit.UIViewPropertyAnimator.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiViewPropertyAnimator {
        main.never()
    }

    /// `UIKit.UIViewPropertyAnimator.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state"))]
    pub fn state(&self) -> UiViewAnimatingState {
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.isRunning`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRunning"))]
    pub fn is_running(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.isReversed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isReversed"))]
    pub fn is_reversed(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewPropertyAnimator.isReversed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isReversed", set))]
    pub fn set_is_reversed(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.fractionComplete`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fractionComplete"))]
    pub fn fraction_complete(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewPropertyAnimator.fractionComplete`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fractionComplete", set))]
    pub fn set_fraction_complete(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.startAnimation()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "startAnimation()"))]
    pub fn start_animation(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.startAnimation(afterDelay:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "startAnimation(afterDelay:)"))]
    pub fn start_animation_after_delay(&self, delay: f64) {
        let _ = delay;
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.pauseAnimation()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pauseAnimation()"))]
    pub fn pause_animation(&self) {
        match self.absent {}
    }
}

impl UiViewPropertyAnimator {
    /// `UIKit.UIViewPropertyAnimator.stopAnimation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stopAnimation(_:)"))]
    pub fn stop_animation(&self, without_finishing: bool) {
        let _ = without_finishing;
        match self.absent {}
    }

    /// `UIKit.UIViewPropertyAnimator.finishAnimation(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "finishAnimation(at:)"))]
    pub fn finish_animation(&self, final_position: UiViewAnimatingPosition) {
        let _ = final_position;
        match self.absent {}
    }
}

/// `UIKit.UIView.SystemAnimation`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIView.SystemAnimation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiViewSystemAnimation(pub usize);

impl UiViewSystemAnimation {
    /// `UIKit.UIView.SystemAnimation.delete`.
    pub const DELETE: UiViewSystemAnimation = UiViewSystemAnimation(0);
}

/// `UIKit.UIView.TintAdjustmentMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIView.TintAdjustmentMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiViewTintAdjustmentMode(pub isize);

impl UiViewTintAdjustmentMode {
    /// `UIKit.UIView.TintAdjustmentMode.automatic`.
    pub const AUTOMATIC: UiViewTintAdjustmentMode = UiViewTintAdjustmentMode(0);

    /// `UIKit.UIView.TintAdjustmentMode.normal`.
    pub const NORMAL: UiViewTintAdjustmentMode = UiViewTintAdjustmentMode(1);

    /// `UIKit.UIView.TintAdjustmentMode.dimmed`.
    pub const DIMMED: UiViewTintAdjustmentMode = UiViewTintAdjustmentMode(2);
}
