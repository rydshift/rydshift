// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AnyUiWindowSceneDelegate {
    /// An object that conforms to `UIKit.UIWindowSceneDelegate` by `value`'s impl of `UiWindowSceneDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiWindowSceneDelegate>(main: MainThread, value: T) -> AnyUiWindowSceneDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIWindowSceneDelegate`, which a type conforms to through an adapter: `AnyUiWindowSceneDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIWindowSceneDelegate")
)]
pub trait UiWindowSceneDelegate: Sized + 'static {
    optional_requirement!("scene(_:continue:)" fn scene_continue(&self, main: MainThread, scene: UiScene, user_activity: NsUserActivity));
    optional_requirement!("sceneDidBecomeActive(_:)" fn scene_did_become_active(&self, main: MainThread, scene: UiScene));
    optional_requirement!("sceneDidDisconnect(_:)" fn scene_did_disconnect(&self, main: MainThread, scene: UiScene));
    optional_requirement!("sceneDidEnterBackground(_:)" fn scene_did_enter_background(&self, main: MainThread, scene: UiScene));
    optional_requirement!("scene(_:didUpdate:)" fn scene_did_update(&self, main: MainThread, scene: UiScene, user_activity: NsUserActivity));
    optional_requirement!("scene(_:restoreInteractionStateWith:)" fn scene_restore_interaction_state_with(&self, main: MainThread, scene: UiScene, state_restoration_activity: NsUserActivity));
    optional_requirement!("scene(_:willConnectTo:options:)" fn scene_will_connect_to_options(&self, main: MainThread, scene: UiScene, session: UiSceneSession, connection_options: UiSceneConnectionOptions));
    optional_requirement!("scene(_:willContinueUserActivityWithType:)" fn scene_will_continue_user_activity_with_type(&self, main: MainThread, scene: UiScene, user_activity_type: String));
    optional_requirement!("sceneWillEnterForeground(_:)" fn scene_will_enter_foreground(&self, main: MainThread, scene: UiScene));
    optional_requirement!("sceneWillResignActive(_:)" fn scene_will_resign_active(&self, main: MainThread, scene: UiScene));
    optional_requirement!("stateRestorationActivity(for:)" fn state_restoration_activity(&self, main: MainThread, scene: UiScene) -> Option<NsUserActivity>);
}

/// `UIKit.UIWindowSceneDestructionRequestOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIWindowSceneDestructionRequestOptions", main_actor)
)]
pub struct UiWindowSceneDestructionRequestOptions {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiWindowSceneDestructionRequestOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiWindowSceneDestructionRequestOptions {
    /// The value as a `UIKit.UISceneDestructionRequestOptions`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_scene_destruction_request_options(&self) -> UiSceneDestructionRequestOptions {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIWindowSceneDestructionRequestOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiWindowSceneDestructionRequestOptions> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiWindowSceneDestructionRequestOptions) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiWindowSceneDestructionRequestOptions {
    /// `UIKit.UIWindowSceneDestructionRequestOptions.windowDismissalAnimation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windowDismissalAnimation"))]
    pub fn window_dismissal_animation(&self) -> UiWindowSceneDismissalAnimation {
        match self.absent {}
    }

    /// Sets `UIKit.UIWindowSceneDestructionRequestOptions.windowDismissalAnimation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "windowDismissalAnimation", set)
    )]
    pub fn set_window_dismissal_animation(&self, value: UiWindowSceneDismissalAnimation) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIWindowSceneDestructionRequestOptions.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiWindowSceneDestructionRequestOptions {
        main.never()
    }
}

/// `UIKit.UIWindowScene.DismissalAnimation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIWindowScene.DismissalAnimation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiWindowSceneDismissalAnimation(pub isize);

impl UiWindowSceneDismissalAnimation {
    /// `UIKit.UIWindowScene.DismissalAnimation.standard`.
    pub const STANDARD: UiWindowSceneDismissalAnimation = UiWindowSceneDismissalAnimation(1);

    /// `UIKit.UIWindowScene.DismissalAnimation.commit`.
    pub const COMMIT: UiWindowSceneDismissalAnimation = UiWindowSceneDismissalAnimation(2);

    /// `UIKit.UIWindowScene.DismissalAnimation.decline`.
    pub const DECLINE: UiWindowSceneDismissalAnimation = UiWindowSceneDismissalAnimation(3);
}

/// `UIKit.UIWindowSceneDragInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIWindowSceneDragInteraction", main_actor)
)]
pub struct UiWindowSceneDragInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiWindowSceneDragInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiWindowSceneDragInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIWindowSceneDragInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiWindowSceneDragInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiWindowSceneDragInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}
