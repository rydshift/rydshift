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

    /// `UIKit.UIPencilInteraction.init(delegate:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(delegate:)"))]
    pub fn with_delegate(
        main: MainThread,
        delegate: &AnyUiPencilInteractionDelegate,
    ) -> UiPencilInteraction {
        let _ = delegate;
        main.never()
    }

    /// `UIKit.UIPencilInteraction.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiPencilInteractionDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPencilInteraction.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiPencilInteractionDelegate>) {
        let _ = value;
        match self.absent {}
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

impl UiPencilInteraction {
    /// `UIKit.UIPencilInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIPencilInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIPencilInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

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
