// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIPointerLockState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPointerLockState", main_actor)
)]
pub struct UiPointerLockState {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPointerLockState {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPointerLockState {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPointerLockState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPointerLockState> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPointerLockState) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPointerLockState {
    /// `UIKit.UIPointerLockState.isLocked`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLocked"))]
    pub fn is_locked(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIPointerLockState.didChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeNotification")
    )]
    pub fn did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIPointerLockState.sceneUserInfoKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sceneUserInfoKey"))]
    pub fn scene_user_info_key(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIPointerLockState.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPointerLockState {
        main.never()
    }
}

/// `UIKit.UIPointerRegion`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPointerRegion", main_actor)
)]
pub struct UiPointerRegion {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPointerRegion {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPointerRegion {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPointerRegion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPointerRegion> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPointerRegion) -> bool {
        let _ = other;
        match self.absent {}
    }
}
