// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UIPencilInteractionDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPencilInteractionDelegate", main_actor)
)]
pub struct AnyUiPencilInteractionDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiPencilInteractionDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiPencilInteractionDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPencilInteractionDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiPencilInteractionDelegate {
    /// An object that conforms to `UIKit.UIPencilInteractionDelegate` by `value`'s impl of `UiPencilInteractionDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiPencilInteractionDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiPencilInteractionDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIPencilInteractionDelegate`, which a type conforms to through an adapter: `AnyUiPencilInteractionDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIPencilInteractionDelegate")
)]
pub trait UiPencilInteractionDelegate: Sized + 'static {
    optional_requirement!("pencilInteraction(_:didReceiveSqueeze:)" fn pencil_interaction_did_receive_squeeze(&self, main: MainThread, interaction: UiPencilInteraction, squeeze: UiPencilInteractionSqueeze));
    optional_requirement!("pencilInteraction(_:didReceiveTap:)" fn pencil_interaction_did_receive_tap(&self, main: MainThread, interaction: UiPencilInteraction, tap: UiPencilInteractionTap));
}

/// `UIKit.UIPencilInteraction.Phase`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIPencilInteraction.Phase")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiPencilInteractionPhase(pub usize);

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

    /// `UIKit.UIPencilInteraction.Squeeze.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPencilInteractionSqueeze {
        main.never()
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
