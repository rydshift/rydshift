// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiSwipeGestureRecognizer {
    /// `UIKit.UISwipeGestureRecognizer.numberOfTouchesRequired`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfTouchesRequired"))]
    pub fn number_of_touches_required(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UISwipeGestureRecognizer.numberOfTouchesRequired`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "numberOfTouchesRequired", set)
    )]
    pub fn set_number_of_touches_required(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISwipeGestureRecognizer.direction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "direction"))]
    pub fn direction(&self) -> UiSwipeGestureRecognizerDirection {
        match self.absent {}
    }

    /// Sets `UIKit.UISwipeGestureRecognizer.direction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "direction", set))]
    pub fn set_direction(&self, value: &UiSwipeGestureRecognizerDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISwipeGestureRecognizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSwipeGestureRecognizer {
        main.never()
    }

    /// `UIKit.UISwipeGestureRecognizer.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiSwipeGestureRecognizer> {
        let _ = coder;
        main.never()
    }
}

/// `UIKit.UISwipeGestureRecognizer.Direction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UISwipeGestureRecognizer.Direction")
)]
pub struct UiSwipeGestureRecognizerDirection {
    pub(crate) absent: Absent,
}

impl Clone for UiSwipeGestureRecognizerDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiSwipeGestureRecognizerDirection {
    /// `UIKit.UISwipeGestureRecognizer.Direction.right`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "right", main_actor))]
    pub fn right(main: MainThread) -> UiSwipeGestureRecognizerDirection {
        main.never()
    }

    /// `UIKit.UISwipeGestureRecognizer.Direction.left`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "left", main_actor))]
    pub fn left(main: MainThread) -> UiSwipeGestureRecognizerDirection {
        main.never()
    }

    /// `UIKit.UISwipeGestureRecognizer.Direction.up`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "up", main_actor))]
    pub fn up(main: MainThread) -> UiSwipeGestureRecognizerDirection {
        main.never()
    }

    /// `UIKit.UISwipeGestureRecognizer.Direction.down`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "down", main_actor))]
    pub fn down(main: MainThread) -> UiSwipeGestureRecognizerDirection {
        main.never()
    }
}
