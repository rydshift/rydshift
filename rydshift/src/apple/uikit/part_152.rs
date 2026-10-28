// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiFocusSystem {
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

/// `UIKit.UIFocusUpdateContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFocusUpdateContext", main_actor)
)]
pub struct UiFocusUpdateContext {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFocusUpdateContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFocusUpdateContext {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFocusUpdateContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFocusUpdateContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFocusUpdateContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiFocusUpdateContext {
    /// `UIKit.UIFocusUpdateContext.previouslyFocusedView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "previouslyFocusedView"))]
    pub fn previously_focused_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIFocusUpdateContext.nextFocusedView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nextFocusedView"))]
    pub fn next_focused_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIFocusUpdateContext.focusHeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusHeading"))]
    pub fn focus_heading(&self) -> UiFocusHeading {
        match self.absent {}
    }

    /// `UIKit.UIFocusUpdateContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiFocusUpdateContext {
        main.never()
    }
}

/// `UIKit.UIFont`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIFont"))]
pub struct UiFont {
    pub(crate) absent: Absent,
}

impl Clone for UiFont {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFont {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFont`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFont> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFont) -> bool {
        let _ = other;
        match self.absent {}
    }
}
