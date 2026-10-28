// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIScene`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIScene", main_actor))]
pub struct UiScene {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiScene {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiScene {
    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIScene`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiScene> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiScene) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiScene {
    /// `UIKit.UIScene.systemProtectionManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "systemProtectionManager"))]
    pub fn system_protection_manager(&self) -> Option<UiSceneSystemProtectionManager> {
        match self.absent {}
    }

    /// `UIKit.UIScene.systemProtectionDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "systemProtectionDidChangeNotification")
    )]
    pub fn system_protection_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIScene.pointerLockState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pointerLockState"))]
    pub fn pointer_lock_state(&self) -> Option<UiPointerLockState> {
        match self.absent {}
    }

    /// `UIKit.UIScene.init(session:connectionOptions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(session:connectionOptions:)")
    )]
    pub fn with_session_connection_options(
        main: MainThread,
        session: &UiSceneSession,
        connection_options: &UiSceneConnectionOptions,
    ) -> UiScene {
        let _ = (session, connection_options);
        main.never()
    }

    /// `UIKit.UIScene.session`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "session"))]
    pub fn session(&self) -> UiSceneSession {
        match self.absent {}
    }

    /// `UIKit.UIScene.activationState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "activationState"))]
    pub fn activation_state(&self) -> UiSceneActivationState {
        match self.absent {}
    }

    /// `UIKit.UIScene.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIScene.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScene.subtitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subtitle"))]
    pub fn subtitle(&self) -> String {
        match self.absent {}
    }

    /// Sets `UIKit.UIScene.subtitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subtitle", set))]
    pub fn set_subtitle(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

impl UiScene {
    /// `UIKit.UIScene.activationConditions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "activationConditions"))]
    pub fn activation_conditions(&self) -> UiSceneActivationConditions {
        match self.absent {}
    }

    /// Sets `UIKit.UIScene.activationConditions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "activationConditions", set))]
    pub fn set_activation_conditions(&self, value: &UiSceneActivationConditions) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScene.willConnectNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willConnectNotification")
    )]
    pub fn will_connect_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIScene.didDisconnectNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didDisconnectNotification")
    )]
    pub fn did_disconnect_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIScene.didActivateNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didActivateNotification")
    )]
    pub fn did_activate_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIScene.willDeactivateNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willDeactivateNotification")
    )]
    pub fn will_deactivate_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIScene.willEnterForegroundNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willEnterForegroundNotification")
    )]
    pub fn will_enter_foreground_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIScene.didEnterBackgroundNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didEnterBackgroundNotification")
    )]
    pub fn did_enter_background_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIScene.extendStateRestoration()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "extendStateRestoration()"))]
    pub fn extend_state_restoration(&self) {
        match self.absent {}
    }

    /// `UIKit.UIScene.completeStateRestoration()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "completeStateRestoration()"))]
    pub fn complete_state_restoration(&self) {
        match self.absent {}
    }
}
