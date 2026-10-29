// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiScene {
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
}

impl UiScene {
    /// `UIKit.UIScene.didEnterBackgroundNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didEnterBackgroundNotification")
    )]
    pub fn did_enter_background_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIScene.pointerLockState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pointerLockState"))]
    pub fn pointer_lock_state(&self) -> Option<UiPointerLockState> {
        match self.absent {}
    }

    /// `UIKit.UIScene.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiScene {
        main.never()
    }
}

/// `UIKit.UISceneActivationConditions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISceneActivationConditions", main_actor)
)]
pub struct UiSceneActivationConditions {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSceneActivationConditions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSceneActivationConditions {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISceneActivationConditions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSceneActivationConditions> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSceneActivationConditions) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSceneActivationConditions {
    /// `UIKit.UISceneActivationConditions.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSceneActivationConditions {
        main.never()
    }

    /// `UIKit.UISceneActivationConditions.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(
        main: MainThread,
        a_decoder: &NsCoder,
    ) -> Option<UiSceneActivationConditions> {
        let _ = a_decoder;
        main.never()
    }

    /// `UIKit.UISceneActivationConditions.canActivateForTargetContentIdentifierPredicate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "canActivateForTargetContentIdentifierPredicate")
    )]
    pub fn can_activate_for_target_content_identifier_predicate(&self) -> NsPredicate {
        match self.absent {}
    }

    /// Sets `UIKit.UISceneActivationConditions.canActivateForTargetContentIdentifierPredicate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "canActivateForTargetContentIdentifierPredicate", set)
    )]
    pub fn set_can_activate_for_target_content_identifier_predicate(&self, value: &NsPredicate) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISceneActivationConditions.prefersToActivateForTargetContentIdentifierPredicate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prefersToActivateForTargetContentIdentifierPredicate")
    )]
    pub fn prefers_to_activate_for_target_content_identifier_predicate(&self) -> NsPredicate {
        match self.absent {}
    }

    /// Sets `UIKit.UISceneActivationConditions.prefersToActivateForTargetContentIdentifierPredicate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "prefersToActivateForTargetContentIdentifierPredicate",
            set
        )
    )]
    pub fn set_prefers_to_activate_for_target_content_identifier_predicate(
        &self,
        value: &NsPredicate,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISceneActivationConditions.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UISceneActivationConditions.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(main: MainThread) -> bool {
        main.never()
    }
}
