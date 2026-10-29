// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UISpringLoadedInteractionBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UISpringLoadedInteractionBehavior", main_actor)
)]
pub struct AnyUiSpringLoadedInteractionBehavior {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiSpringLoadedInteractionBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiSpringLoadedInteractionBehavior {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiSpringLoadedInteractionBehavior) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiSpringLoadedInteractionBehavior {
    /// An object that conforms to `UIKit.UISpringLoadedInteractionBehavior` by `value`'s impl of `UiSpringLoadedInteractionBehavior`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiSpringLoadedInteractionBehavior>(
        main: MainThread,
        value: T,
    ) -> AnyUiSpringLoadedInteractionBehavior {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UISpringLoadedInteractionBehavior`, which a type conforms to through an adapter: `AnyUiSpringLoadedInteractionBehavior::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UISpringLoadedInteractionBehavior")
)]
pub trait UiSpringLoadedInteractionBehavior: Sized + 'static {
    /// `UIKit.UISpringLoadedInteractionBehavior.interactionDidFinish(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "interactionDidFinish(_:)")
    )]
    fn interaction_did_finish(&self, main: MainThread, interaction: UiSpringLoadedInteraction) {
        let _ = interaction;
        main.never()
    }

    /// `UIKit.UISpringLoadedInteractionBehavior.shouldAllow(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "shouldAllow(_:with:)"))]
    fn should_allow(
        &self,
        main: MainThread,
        interaction: UiSpringLoadedInteraction,
        context: AnyUiSpringLoadedInteractionContext,
    ) -> bool;
}

/// `any UIKit.UISpringLoadedInteractionContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UISpringLoadedInteractionContext", main_actor)
)]
pub struct AnyUiSpringLoadedInteractionContext {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiSpringLoadedInteractionContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiSpringLoadedInteractionContext {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiSpringLoadedInteractionContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UISpringLoadedInteractionEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UISpringLoadedInteractionEffect", main_actor)
)]
pub struct AnyUiSpringLoadedInteractionEffect {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiSpringLoadedInteractionEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiSpringLoadedInteractionEffect {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiSpringLoadedInteractionEffect) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiSpringLoadedInteractionEffect {
    /// An object that conforms to `UIKit.UISpringLoadedInteractionEffect` by `value`'s impl of `UiSpringLoadedInteractionEffect`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiSpringLoadedInteractionEffect>(
        main: MainThread,
        value: T,
    ) -> AnyUiSpringLoadedInteractionEffect {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UISpringLoadedInteractionEffect`, which a type conforms to through an adapter: `AnyUiSpringLoadedInteractionEffect::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UISpringLoadedInteractionEffect")
)]
pub trait UiSpringLoadedInteractionEffect: Sized + 'static {
    /// `UIKit.UISpringLoadedInteractionEffect.interaction(_:didChangeWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "interaction(_:didChangeWith:)")
    )]
    fn interaction(
        &self,
        main: MainThread,
        interaction: UiSpringLoadedInteraction,
        context: AnyUiSpringLoadedInteractionContext,
    );
}

/// `UIKit.UISpringLoadedInteractionEffectState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UISpringLoadedInteractionEffectState")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiSpringLoadedInteractionEffectState(pub isize);

impl UiSpringLoadedInteractionEffectState {
    /// `UIKit.UISpringLoadedInteractionEffectState.inactive`.
    pub const INACTIVE: UiSpringLoadedInteractionEffectState =
        UiSpringLoadedInteractionEffectState(0);

    /// `UIKit.UISpringLoadedInteractionEffectState.possible`.
    pub const POSSIBLE: UiSpringLoadedInteractionEffectState =
        UiSpringLoadedInteractionEffectState(1);

    /// `UIKit.UISpringLoadedInteractionEffectState.activating`.
    pub const ACTIVATING: UiSpringLoadedInteractionEffectState =
        UiSpringLoadedInteractionEffectState(2);

    /// `UIKit.UISpringLoadedInteractionEffectState.activated`.
    pub const ACTIVATED: UiSpringLoadedInteractionEffectState =
        UiSpringLoadedInteractionEffectState(3);
}

/// `any UIKit.UISpringLoadedInteractionSupporting`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UISpringLoadedInteractionSupporting", main_actor)
)]
pub struct AnyUiSpringLoadedInteractionSupporting {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiSpringLoadedInteractionSupporting {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiSpringLoadedInteractionSupporting {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiSpringLoadedInteractionSupporting) -> bool {
        let _ = other;
        match self.absent {}
    }
}
