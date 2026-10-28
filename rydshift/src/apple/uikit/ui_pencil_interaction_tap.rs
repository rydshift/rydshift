// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIPencilInteraction.Tap`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPencilInteraction.Tap", main_actor)
)]
pub struct UiPencilInteractionTap {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPencilInteractionTap {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPencilInteractionTap {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPencilInteraction.Tap`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPencilInteractionTap> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPencilInteractionTap) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
}

/// `UIKit.UIPencilPreferredAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIPencilPreferredAction")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiPencilPreferredAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "ignore"))]
    Ignore,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "switchEraser"))]
    SwitchEraser,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "switchPrevious"))]
    SwitchPrevious,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "showColorPalette"))]
    ShowColorPalette,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "showInkAttributes"))]
    ShowInkAttributes,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "showContextualPalette"))]
    ShowContextualPalette,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "runSystemShortcut"))]
    RunSystemShortcut,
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
}

impl UiPercentDrivenInteractiveTransition {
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
}
