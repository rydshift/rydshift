// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPencilInteractionTap {
    /// `UIKit.UIPencilInteraction.Tap.timestamp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timestamp"))]
    pub fn timestamp(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIPencilInteraction.Tap.hoverPose`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hoverPose"))]
    pub fn hover_pose(&self) -> Option<UiPencilHoverPose> {
        match self.absent {}
    }

    /// `UIKit.UIPencilInteraction.Tap.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPencilInteractionTap {
        main.never()
    }
}

/// `UIKit.UIPencilPreferredAction`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIPencilPreferredAction"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiPencilPreferredAction(pub isize);

impl UiPencilPreferredAction {
    /// `UIKit.UIPencilPreferredAction.ignore`.
    pub const IGNORE: UiPencilPreferredAction = UiPencilPreferredAction(0);

    /// `UIKit.UIPencilPreferredAction.switchEraser`.
    pub const SWITCH_ERASER: UiPencilPreferredAction = UiPencilPreferredAction(1);

    /// `UIKit.UIPencilPreferredAction.switchPrevious`.
    pub const SWITCH_PREVIOUS: UiPencilPreferredAction = UiPencilPreferredAction(2);

    /// `UIKit.UIPencilPreferredAction.showColorPalette`.
    pub const SHOW_COLOR_PALETTE: UiPencilPreferredAction = UiPencilPreferredAction(3);

    /// `UIKit.UIPencilPreferredAction.showInkAttributes`.
    pub const SHOW_INK_ATTRIBUTES: UiPencilPreferredAction = UiPencilPreferredAction(4);

    /// `UIKit.UIPencilPreferredAction.showContextualPalette`.
    pub const SHOW_CONTEXTUAL_PALETTE: UiPencilPreferredAction = UiPencilPreferredAction(5);

    /// `UIKit.UIPencilPreferredAction.runSystemShortcut`.
    pub const RUN_SYSTEM_SHORTCUT: UiPencilPreferredAction = UiPencilPreferredAction(6);
}

/// `UIKit.UIPercentDrivenInteractiveTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPercentDrivenInteractiveTransition", main_actor)
)]
pub struct UiPercentDrivenInteractiveTransition {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPercentDrivenInteractiveTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPercentDrivenInteractiveTransition {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPercentDrivenInteractiveTransition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPercentDrivenInteractiveTransition> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPercentDrivenInteractiveTransition) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPercentDrivenInteractiveTransition {
    /// `UIKit.UIPercentDrivenInteractiveTransition.duration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIPercentDrivenInteractiveTransition.percentComplete`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentComplete"))]
    pub fn percent_complete(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIPercentDrivenInteractiveTransition.completionSpeed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "completionSpeed"))]
    pub fn completion_speed(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIPercentDrivenInteractiveTransition.completionSpeed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "completionSpeed", set))]
    pub fn set_completion_speed(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPercentDrivenInteractiveTransition.completionCurve`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "completionCurve"))]
    pub fn completion_curve(&self) -> UiViewAnimationCurve {
        match self.absent {}
    }

    /// Sets `UIKit.UIPercentDrivenInteractiveTransition.completionCurve`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "completionCurve", set))]
    pub fn set_completion_curve(&self, value: UiViewAnimationCurve) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPercentDrivenInteractiveTransition.timingCurve`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timingCurve"))]
    pub fn timing_curve(&self) -> Option<AnyUiTimingCurveProvider> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPercentDrivenInteractiveTransition.timingCurve`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timingCurve", set))]
    pub fn set_timing_curve(&self, value: Option<&AnyUiTimingCurveProvider>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPercentDrivenInteractiveTransition.wantsInteractiveStart`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wantsInteractiveStart"))]
    pub fn wants_interactive_start(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIPercentDrivenInteractiveTransition.wantsInteractiveStart`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "wantsInteractiveStart", set)
    )]
    pub fn set_wants_interactive_start(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiPercentDrivenInteractiveTransition {
    /// `UIKit.UIPercentDrivenInteractiveTransition.pause()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pause()"))]
    pub fn pause(&self) {
        match self.absent {}
    }

    /// `UIKit.UIPercentDrivenInteractiveTransition.update(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "update(_:)"))]
    pub fn update(&self, percent_complete: f64) {
        let _ = percent_complete;
        match self.absent {}
    }

    /// `UIKit.UIPercentDrivenInteractiveTransition.cancel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancel()"))]
    pub fn cancel(&self) {
        match self.absent {}
    }

    /// `UIKit.UIPercentDrivenInteractiveTransition.finish()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "finish()"))]
    pub fn finish(&self) {
        match self.absent {}
    }

    /// `UIKit.UIPercentDrivenInteractiveTransition.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPercentDrivenInteractiveTransition {
        main.never()
    }

    /// `UIKit.UIPercentDrivenInteractiveTransition.startInteractiveTransition(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "startInteractiveTransition(_:)")
    )]
    pub fn start_interactive_transition(
        &self,
        transition_context: &AnyUiViewControllerContextTransitioning,
    ) {
        let _ = transition_context;
        match self.absent {}
    }
}
