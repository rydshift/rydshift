// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIPointerEffect.TintMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIPointerEffect.TintMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiPointerEffectTintMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "overlay"))]
    Overlay,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "underlay"))]
    Underlay,
}

/// `UIKit.UIPointerInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPointerInteraction", main_actor)
)]
pub struct UiPointerInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPointerInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPointerInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPointerInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPointerInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPointerInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPointerInteraction {
    /// `UIKit.UIPointerInteraction.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiPointerInteractionDelegate> {
        match self.absent {}
    }

    /// `UIKit.UIPointerInteraction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIPointerInteraction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPointerInteraction.init(delegate:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(delegate:)"))]
    pub fn with_delegate(
        main: MainThread,
        delegate: Option<&AnyUiPointerInteractionDelegate>,
    ) -> UiPointerInteraction {
        let _ = delegate;
        main.never()
    }

    /// `UIKit.UIPointerInteraction.invalidate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidate()"))]
    pub fn invalidate(&self) {
        match self.absent {}
    }

    /// `UIKit.UIPointerInteraction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPointerInteraction {
        main.never()
    }

    /// `UIKit.UIPointerInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIPointerInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIPointerInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

/// `any UIKit.UIPointerInteractionAnimating`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPointerInteractionAnimating", main_actor)
)]
pub struct AnyUiPointerInteractionAnimating {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiPointerInteractionAnimating {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiPointerInteractionAnimating {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPointerInteractionAnimating) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UIPointerInteractionDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPointerInteractionDelegate", main_actor)
)]
pub struct AnyUiPointerInteractionDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiPointerInteractionDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiPointerInteractionDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPointerInteractionDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiPointerInteractionDelegate {
    /// An object that conforms to `UIKit.UIPointerInteractionDelegate` by `value`'s impl of `UiPointerInteractionDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiPointerInteractionDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiPointerInteractionDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIPointerInteractionDelegate`, which a type conforms to through an adapter: `AnyUiPointerInteractionDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIPointerInteractionDelegate")
)]
pub trait UiPointerInteractionDelegate: Sized + 'static {
    optional_requirement!("pointerInteraction(_:regionFor:defaultRegion:)" fn pointer_interaction_region_for_default_region(&self, main: MainThread, interaction: UiPointerInteraction, request: UiPointerRegionRequest, default_region: UiPointerRegion) -> Option<UiPointerRegion>);
    optional_requirement!("pointerInteraction(_:styleFor:)" fn pointer_interaction_style_for(&self, main: MainThread, interaction: UiPointerInteraction, region: UiPointerRegion) -> Option<UiPointerStyle>);
    optional_requirement!("pointerInteraction(_:willEnter:animator:)" fn pointer_interaction_will_enter_animator(&self, main: MainThread, interaction: UiPointerInteraction, region: UiPointerRegion, animator: AnyUiPointerInteractionAnimating));
    optional_requirement!("pointerInteraction(_:willExit:animator:)" fn pointer_interaction_will_exit_animator(&self, main: MainThread, interaction: UiPointerInteraction, region: UiPointerRegion, animator: AnyUiPointerInteractionAnimating));
}
