// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIVisualEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIVisualEffect", main_actor)
)]
pub struct UiVisualEffect {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiVisualEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiVisualEffect {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIVisualEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiVisualEffect> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiVisualEffect) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiVisualEffect {
    /// `UIKit.UIVisualEffect.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiVisualEffect> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIVisualEffect.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiVisualEffect {
        main.never()
    }

    /// `UIKit.UIVisualEffect.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIVisualEffect.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(main: MainThread) -> bool {
        main.never()
    }
}
