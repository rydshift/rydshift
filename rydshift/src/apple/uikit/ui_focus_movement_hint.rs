// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIFocusMovementHint`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIFocusMovementHint"))]
pub struct UiFocusMovementHint {
    pub(crate) absent: Absent,
}

impl Clone for UiFocusMovementHint {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFocusMovementHint {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFocusMovementHint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFocusMovementHint> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFocusMovementHint) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiFocusMovementHint {
    /// `UIKit.UIFocusMovementHint.movementDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "movementDirection"))]
    pub fn movement_direction(&self) -> CgVector {
        match self.absent {}
    }

    /// `UIKit.UIFocusMovementHint.rotation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rotation"))]
    pub fn rotation(&self) -> CgVector {
        match self.absent {}
    }

    /// `UIKit.UIFocusMovementHint.translation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "translation"))]
    pub fn translation(&self) -> CgVector {
        match self.absent {}
    }
}

/// `UIKit.UIFocusSoundIdentifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIFocusSoundIdentifier")
)]
pub struct UiFocusSoundIdentifier {
    pub(crate) absent: Absent,
}

impl Clone for UiFocusSoundIdentifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFocusSoundIdentifier {
    /// `UIKit.UIFocusSoundIdentifier.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> UiFocusSoundIdentifier {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIFocusSoundIdentifier.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiFocusSoundIdentifier {
        let _ = raw_value;
        platform.never()
    }
}

/// `UIKit.UIFocusSystem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFocusSystem", main_actor)
)]
pub struct UiFocusSystem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFocusSystem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFocusSystem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFocusSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFocusSystem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFocusSystem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiFocusSystem {
    /// `UIKit.UIFocusSystem.focusSystem(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "focusSystem(for:)"))]
    pub fn focus_system(
        main: MainThread,
        environment: &AnyUiFocusEnvironment,
    ) -> Option<UiFocusSystem> {
        let _ = environment;
        main.never()
    }

    /// `UIKit.UIFocusSystem.focusedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusedItem"))]
    pub fn focused_item(&self) -> Option<AnyUiFocusItem> {
        match self.absent {}
    }

    /// `UIKit.UIFocusSystem.requestFocusUpdate(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "requestFocusUpdate(to:)"))]
    pub fn request_focus_update(&self, environment: &AnyUiFocusEnvironment) {
        let _ = environment;
        match self.absent {}
    }

    /// `UIKit.UIFocusSystem.updateFocusIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateFocusIfNeeded()"))]
    pub fn update_focus_if_needed(&self) {
        match self.absent {}
    }

    /// `UIKit.UIFocusSystem.didUpdateNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didUpdateNotification")
    )]
    pub fn did_update_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIFocusSystem.movementDidFailNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "movementDidFailNotification")
    )]
    pub fn movement_did_fail_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIFocusSystem.focusUpdateContextUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "focusUpdateContextUserInfoKey")
    )]
    pub fn focus_update_context_user_info_key(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIFocusSystem.animationCoordinatorUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "animationCoordinatorUserInfoKey")
    )]
    pub fn animation_coordinator_user_info_key(main: MainThread) -> String {
        main.never()
    }
}
