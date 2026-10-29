// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIScene.ConnectionOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIScene.ConnectionOptions", main_actor)
)]
pub struct UiSceneConnectionOptions {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSceneConnectionOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSceneConnectionOptions {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIScene.ConnectionOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSceneConnectionOptions> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSceneConnectionOptions) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSceneConnectionOptions {
    /// `UIKit.UIScene.ConnectionOptions.sourceApplication`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceApplication"))]
    pub fn source_application(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIScene.ConnectionOptions.handoffUserActivityType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "handoffUserActivityType"))]
    pub fn handoff_user_activity_type(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIScene.ConnectionOptions.shortcutItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shortcutItem"))]
    pub fn shortcut_item(&self) -> Option<UiApplicationShortcutItem> {
        match self.absent {}
    }

    /// `UIKit.UIScene.ConnectionOptions.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSceneConnectionOptions {
        main.never()
    }
}

/// `any UIKit.UISceneDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UISceneDelegate", main_actor)
)]
pub struct AnyUiSceneDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiSceneDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiSceneDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiSceneDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiSceneDelegate {
    /// An object that conforms to `UIKit.UISceneDelegate` by `value`'s impl of `UiSceneDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiSceneDelegate>(main: MainThread, value: T) -> AnyUiSceneDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UISceneDelegate`, which a type conforms to through an adapter: `AnyUiSceneDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UISceneDelegate"))]
pub trait UiSceneDelegate: Sized + 'static {
    /// `UIKit.UISceneDelegate.scene(_:continue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "scene(_:continue:)"))]
    fn scene_continue(&self, main: MainThread, scene: UiScene, user_activity: NsUserActivity) {
        let _ = (scene, user_activity);
        main.never()
    }

    /// `UIKit.UISceneDelegate.sceneDidBecomeActive(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "sceneDidBecomeActive(_:)")
    )]
    fn scene_did_become_active(&self, main: MainThread, scene: UiScene) {
        let _ = scene;
        main.never()
    }

    /// `UIKit.UISceneDelegate.sceneDidDisconnect(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "sceneDidDisconnect(_:)"))]
    fn scene_did_disconnect(&self, main: MainThread, scene: UiScene) {
        let _ = scene;
        main.never()
    }

    /// `UIKit.UISceneDelegate.sceneDidEnterBackground(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "sceneDidEnterBackground(_:)")
    )]
    fn scene_did_enter_background(&self, main: MainThread, scene: UiScene) {
        let _ = scene;
        main.never()
    }

    /// `UIKit.UISceneDelegate.scene(_:didUpdate:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "scene(_:didUpdate:)"))]
    fn scene_did_update(&self, main: MainThread, scene: UiScene, user_activity: NsUserActivity) {
        let _ = (scene, user_activity);
        main.never()
    }

    /// `UIKit.UISceneDelegate.scene(_:restoreInteractionStateWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scene(_:restoreInteractionStateWith:)")
    )]
    fn scene_restore_interaction_state_with(
        &self,
        main: MainThread,
        scene: UiScene,
        state_restoration_activity: NsUserActivity,
    ) {
        let _ = (scene, state_restoration_activity);
        main.never()
    }

    /// `UIKit.UISceneDelegate.scene(_:willConnectTo:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scene(_:willConnectTo:options:)")
    )]
    fn scene_will_connect_to_options(
        &self,
        main: MainThread,
        scene: UiScene,
        session: UiSceneSession,
        connection_options: UiSceneConnectionOptions,
    ) {
        let _ = (scene, session, connection_options);
        main.never()
    }

    /// `UIKit.UISceneDelegate.scene(_:willContinueUserActivityWithType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scene(_:willContinueUserActivityWithType:)")
    )]
    fn scene_will_continue_user_activity_with_type(
        &self,
        main: MainThread,
        scene: UiScene,
        user_activity_type: String,
    ) {
        let _ = (scene, user_activity_type);
        main.never()
    }

    /// `UIKit.UISceneDelegate.sceneWillEnterForeground(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "sceneWillEnterForeground(_:)")
    )]
    fn scene_will_enter_foreground(&self, main: MainThread, scene: UiScene) {
        let _ = scene;
        main.never()
    }

    /// `UIKit.UISceneDelegate.sceneWillResignActive(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "sceneWillResignActive(_:)")
    )]
    fn scene_will_resign_active(&self, main: MainThread, scene: UiScene) {
        let _ = scene;
        main.never()
    }

    /// `UIKit.UISceneDelegate.stateRestorationActivity(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "stateRestorationActivity(for:)")
    )]
    fn state_restoration_activity(
        &self,
        main: MainThread,
        scene: UiScene,
    ) -> Option<NsUserActivity> {
        let _ = scene;
        main.never()
    }
}
