// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
