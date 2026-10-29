// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UISplitViewController.SplitBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UISplitViewController.SplitBehavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiSplitViewControllerSplitBehavior(pub isize);

impl UiSplitViewControllerSplitBehavior {
    /// `UIKit.UISplitViewController.SplitBehavior.automatic`.
    pub const AUTOMATIC: UiSplitViewControllerSplitBehavior = UiSplitViewControllerSplitBehavior(0);

    /// `UIKit.UISplitViewController.SplitBehavior.tile`.
    pub const TILE: UiSplitViewControllerSplitBehavior = UiSplitViewControllerSplitBehavior(1);

    /// `UIKit.UISplitViewController.SplitBehavior.overlay`.
    pub const OVERLAY: UiSplitViewControllerSplitBehavior = UiSplitViewControllerSplitBehavior(2);

    /// `UIKit.UISplitViewController.SplitBehavior.displace`.
    pub const DISPLACE: UiSplitViewControllerSplitBehavior = UiSplitViewControllerSplitBehavior(3);
}

/// `UIKit.UISplitViewController.Style`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UISplitViewController.Style")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiSplitViewControllerStyle(pub isize);

impl UiSplitViewControllerStyle {
    /// `UIKit.UISplitViewController.Style.unspecified`.
    pub const UNSPECIFIED: UiSplitViewControllerStyle = UiSplitViewControllerStyle(0);

    /// `UIKit.UISplitViewController.Style.doubleColumn`.
    pub const DOUBLE_COLUMN: UiSplitViewControllerStyle = UiSplitViewControllerStyle(1);

    /// `UIKit.UISplitViewController.Style.tripleColumn`.
    pub const TRIPLE_COLUMN: UiSplitViewControllerStyle = UiSplitViewControllerStyle(2);
}

/// `UIKit.UISpringLoadedInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISpringLoadedInteraction", main_actor)
)]
pub struct UiSpringLoadedInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSpringLoadedInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSpringLoadedInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISpringLoadedInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSpringLoadedInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSpringLoadedInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSpringLoadedInteraction {
    /// `UIKit.UISpringLoadedInteraction.init(interactionBehavior:interactionEffect:activationHandler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(interactionBehavior:interactionEffect:activationHandler:)",
            callback = "main"
        )
    )]
    pub fn with_interaction_behavior_interaction_effect_activation_handler(
        main: MainThread,
        interaction_behavior: Option<&AnyUiSpringLoadedInteractionBehavior>,
        interaction_effect: Option<&AnyUiSpringLoadedInteractionEffect>,
        handler: Box<dyn FnMut(UiSpringLoadedInteraction, AnyUiSpringLoadedInteractionContext)>,
    ) -> UiSpringLoadedInteraction {
        let _ = (interaction_behavior, interaction_effect, handler);
        main.never()
    }

    /// `UIKit.UISpringLoadedInteraction.init(activationHandler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(activationHandler:)", callback = "main")
    )]
    pub fn with_activation_handler(
        main: MainThread,
        handler: Box<dyn FnMut(UiSpringLoadedInteraction, AnyUiSpringLoadedInteractionContext)>,
    ) -> UiSpringLoadedInteraction {
        let _ = handler;
        main.never()
    }

    /// `UIKit.UISpringLoadedInteraction.interactionBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interactionBehavior"))]
    pub fn interaction_behavior(&self) -> AnyUiSpringLoadedInteractionBehavior {
        match self.absent {}
    }

    /// `UIKit.UISpringLoadedInteraction.interactionEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interactionEffect"))]
    pub fn interaction_effect(&self) -> AnyUiSpringLoadedInteractionEffect {
        match self.absent {}
    }

    /// `UIKit.UISpringLoadedInteraction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSpringLoadedInteraction {
        main.never()
    }

    /// `UIKit.UISpringLoadedInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UISpringLoadedInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UISpringLoadedInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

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
    optional_requirement!("interactionDidFinish(_:)" fn interaction_did_finish(&self, main: MainThread, interaction: UiSpringLoadedInteraction));

    /// `UIKit.UISpringLoadedInteractionBehavior.shouldAllow(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "shouldAllow(_:with:)"))]
    fn should_allow(
        &self,
        main: MainThread,
        interaction: UiSpringLoadedInteraction,
        context: AnyUiSpringLoadedInteractionContext,
    ) -> bool;
}
