// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIRotationGestureRecognizer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIRotationGestureRecognizer", main_actor)
)]
pub struct UiRotationGestureRecognizer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiRotationGestureRecognizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiRotationGestureRecognizer {
    /// The value as a `UIKit.UIGestureRecognizer`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_gesture_recognizer(&self) -> UiGestureRecognizer {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIRotationGestureRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiRotationGestureRecognizer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiRotationGestureRecognizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiRotationGestureRecognizer {
    /// `UIKit.UIRotationGestureRecognizer.rotation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rotation"))]
    pub fn rotation(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIRotationGestureRecognizer.rotation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rotation", set))]
    pub fn set_rotation(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIRotationGestureRecognizer.velocity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "velocity"))]
    pub fn velocity(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIRotationGestureRecognizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiRotationGestureRecognizer {
        main.never()
    }

    /// `UIKit.UIRotationGestureRecognizer.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiRotationGestureRecognizer> {
        let _ = coder;
        main.never()
    }
}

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

    /// `UIKit.UIScene.systemProtectionManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "systemProtectionManager"))]
    pub fn system_protection_manager(&self) -> Option<UiSceneSystemProtectionManager> {
        match self.absent {}
    }

    /// `UIKit.UIScene.systemProtectionDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "systemProtectionDidChangeNotification",
            nonisolated
        )
    )]
    pub fn system_protection_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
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

    /// `UIKit.UIScene.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiSceneDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIScene.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiSceneDelegate>) {
        let _ = value;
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
}
