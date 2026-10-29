// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPencilInteractionPhase {
    /// `UIKit.UIPencilInteraction.Phase.began`.
    pub const BEGAN: UiPencilInteractionPhase = UiPencilInteractionPhase(0);

    /// `UIKit.UIPencilInteraction.Phase.changed`.
    pub const CHANGED: UiPencilInteractionPhase = UiPencilInteractionPhase(1);

    /// `UIKit.UIPencilInteraction.Phase.ended`.
    pub const ENDED: UiPencilInteractionPhase = UiPencilInteractionPhase(2);

    /// `UIKit.UIPencilInteraction.Phase.cancelled`.
    pub const CANCELLED: UiPencilInteractionPhase = UiPencilInteractionPhase(3);
}

/// `UIKit.UIPencilInteraction.Squeeze`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPencilInteraction.Squeeze", main_actor)
)]
pub struct UiPencilInteractionSqueeze {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPencilInteractionSqueeze {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPencilInteractionSqueeze {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPencilInteraction.Squeeze`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPencilInteractionSqueeze> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPencilInteractionSqueeze) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPencilInteractionSqueeze {
    /// `UIKit.UIPencilInteraction.Squeeze.timestamp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timestamp"))]
    pub fn timestamp(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIPencilInteraction.Squeeze.phase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "phase"))]
    pub fn phase(&self) -> UiPencilInteractionPhase {
        match self.absent {}
    }

    /// `UIKit.UIPencilInteraction.Squeeze.hoverPose`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hoverPose"))]
    pub fn hover_pose(&self) -> Option<UiPencilHoverPose> {
        match self.absent {}
    }
}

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
