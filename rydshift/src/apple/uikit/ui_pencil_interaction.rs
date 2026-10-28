// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIPencilInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPencilInteraction", main_actor)
)]
pub struct UiPencilInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPencilInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPencilInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPencilInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPencilInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPencilInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPencilInteraction {
    /// `UIKit.UIPencilInteraction.preferredTapAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "preferredTapAction"))]
    pub fn preferred_tap_action(main: MainThread) -> UiPencilPreferredAction {
        main.never()
    }

    /// `UIKit.UIPencilInteraction.preferredSqueezeAction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "preferredSqueezeAction")
    )]
    pub fn preferred_squeeze_action(main: MainThread) -> UiPencilPreferredAction {
        main.never()
    }

    /// `UIKit.UIPencilInteraction.prefersPencilOnlyDrawing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "prefersPencilOnlyDrawing")
    )]
    pub fn prefers_pencil_only_drawing(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIPencilInteraction.prefersHoverToolPreview`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "prefersHoverToolPreview")
    )]
    pub fn prefers_hover_tool_preview(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIPencilInteraction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIPencilInteraction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPencilInteraction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPencilInteraction {
        main.never()
    }
}

/// `UIKit.UIPencilInteraction.Phase`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIPencilInteraction.Phase")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiPencilInteractionPhase {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "began"))]
    Began,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "changed"))]
    Changed,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "ended"))]
    Ended,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cancelled"))]
    Cancelled,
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
