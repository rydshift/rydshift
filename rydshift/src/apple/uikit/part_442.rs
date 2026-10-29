// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AnyUiTextInputTraits {
    /// An object that conforms to `UIKit.UITextInputTraits` by `value`'s impl of `UiTextInputTraits`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiTextInputTraits>(main: MainThread, value: T) -> AnyUiTextInputTraits {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UITextInputTraits`, which a type conforms to through an adapter: `AnyUiTextInputTraits::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UITextInputTraits"))]
pub trait UiTextInputTraits: Sized + 'static {}

/// `UIKit.UITextInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextInteraction", main_actor)
)]
pub struct UiTextInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextInteraction {
    /// `UIKit.UITextInteraction.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiTextInteractionDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextInteraction.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiTextInteractionDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextInteraction.textInteractionMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textInteractionMode"))]
    pub fn text_interaction_mode(&self) -> UiTextInteractionMode {
        match self.absent {}
    }

    /// `UIKit.UITextInteraction.gesturesForFailureRequirements`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "gesturesForFailureRequirements")
    )]
    pub fn gestures_for_failure_requirements(&self) -> Vec<UiGestureRecognizer> {
        match self.absent {}
    }

    /// `UIKit.UITextInteraction.init(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(for:)"))]
    pub fn with_for(main: MainThread, mode: UiTextInteractionMode) -> UiTextInteraction {
        let _ = mode;
        main.never()
    }

    /// `UIKit.UITextInteraction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTextInteraction {
        main.never()
    }

    /// `UIKit.UITextInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UITextInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UITextInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

/// `any UIKit.UITextInteractionDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextInteractionDelegate", main_actor)
)]
pub struct AnyUiTextInteractionDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextInteractionDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextInteractionDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextInteractionDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiTextInteractionDelegate {
    /// An object that conforms to `UIKit.UITextInteractionDelegate` by `value`'s impl of `UiTextInteractionDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiTextInteractionDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiTextInteractionDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UITextInteractionDelegate`, which a type conforms to through an adapter: `AnyUiTextInteractionDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UITextInteractionDelegate")
)]
pub trait UiTextInteractionDelegate: Sized + 'static {
    /// `UIKit.UITextInteractionDelegate.interactionDidEnd(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "interactionDidEnd(_:)"))]
    fn interaction_did_end(&self, main: MainThread, interaction: UiTextInteraction) {
        let _ = interaction;
        main.never()
    }

    /// `UIKit.UITextInteractionDelegate.interactionShouldBegin(_:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "interactionShouldBegin(_:at:)")
    )]
    fn interaction_should_begin(
        &self,
        main: MainThread,
        interaction: UiTextInteraction,
        point: CgPoint,
    ) -> bool {
        let _ = (interaction, point);
        main.never()
    }

    /// `UIKit.UITextInteractionDelegate.interactionWillBegin(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "interactionWillBegin(_:)")
    )]
    fn interaction_will_begin(&self, main: MainThread, interaction: UiTextInteraction) {
        let _ = interaction;
        main.never()
    }
}

/// `UIKit.UITextInteractionMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UITextInteractionMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTextInteractionMode(pub isize);

impl UiTextInteractionMode {
    /// `UIKit.UITextInteractionMode.editable`.
    pub const EDITABLE: UiTextInteractionMode = UiTextInteractionMode(0);

    /// `UIKit.UITextInteractionMode.nonEditable`.
    pub const NON_EDITABLE: UiTextInteractionMode = UiTextInteractionMode(1);
}
