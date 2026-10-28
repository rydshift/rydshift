// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIStoryboardUnwindSegueSource`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIStoryboardUnwindSegueSource", main_actor)
)]
pub struct UiStoryboardUnwindSegueSource {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiStoryboardUnwindSegueSource {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiStoryboardUnwindSegueSource {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIStoryboardUnwindSegueSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiStoryboardUnwindSegueSource> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiStoryboardUnwindSegueSource) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiStoryboardUnwindSegueSource {
    /// `UIKit.UIStoryboardUnwindSegueSource.source`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "source"))]
    pub fn source(&self) -> UiViewController {
        match self.absent {}
    }
}

/// `UIKit.UISwipeActionsConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISwipeActionsConfiguration", main_actor)
)]
pub struct UiSwipeActionsConfiguration {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSwipeActionsConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSwipeActionsConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISwipeActionsConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSwipeActionsConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSwipeActionsConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSwipeActionsConfiguration {
    /// `UIKit.UISwipeActionsConfiguration.init(actions:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(actions:)"))]
    pub fn with_actions(
        main: MainThread,
        actions: &[&UiContextualAction],
    ) -> UiSwipeActionsConfiguration {
        let _ = actions;
        main.never()
    }

    /// `UIKit.UISwipeActionsConfiguration.actions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "actions"))]
    pub fn actions(&self) -> Vec<UiContextualAction> {
        match self.absent {}
    }

    /// `UIKit.UISwipeActionsConfiguration.performsFirstActionWithFullSwipe`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "performsFirstActionWithFullSwipe")
    )]
    pub fn performs_first_action_with_full_swipe(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISwipeActionsConfiguration.performsFirstActionWithFullSwipe`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "performsFirstActionWithFullSwipe", set)
    )]
    pub fn set_performs_first_action_with_full_swipe(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISwipeActionsConfiguration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSwipeActionsConfiguration {
        main.never()
    }
}

/// `UIKit.UISwipeGestureRecognizer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISwipeGestureRecognizer", main_actor)
)]
pub struct UiSwipeGestureRecognizer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSwipeGestureRecognizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSwipeGestureRecognizer {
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

    /// The value, where `object` is a `UIKit.UISwipeGestureRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSwipeGestureRecognizer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSwipeGestureRecognizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}
