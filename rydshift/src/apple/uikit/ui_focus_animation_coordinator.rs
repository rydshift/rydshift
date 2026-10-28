// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIFocusAnimationCoordinator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFocusAnimationCoordinator", main_actor)
)]
pub struct UiFocusAnimationCoordinator {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFocusAnimationCoordinator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFocusAnimationCoordinator {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFocusAnimationCoordinator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFocusAnimationCoordinator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFocusAnimationCoordinator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiFocusAnimationCoordinator {
    /// `UIKit.UIFocusAnimationCoordinator.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiFocusAnimationCoordinator {
        main.never()
    }
}

/// `UIKit.UIFocusDebugger`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFocusDebugger", main_actor)
)]
pub struct UiFocusDebugger {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFocusDebugger {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFocusDebugger {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFocusDebugger`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFocusDebugger> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFocusDebugger) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiFocusDebugger {
    /// `UIKit.UIFocusDebugger.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiFocusDebugger {
        main.never()
    }
}

/// `UIKit.UIFocusEffect`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIFocusEffect"))]
pub struct UiFocusEffect {
    pub(crate) absent: Absent,
}

impl Clone for UiFocusEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFocusEffect {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFocusEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFocusEffect> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFocusEffect) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiFocusEffect {
    /// `UIKit.UIFocusEffect.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiFocusEffect {
        platform.never()
    }
}

/// `UIKit.UIFocusGroupPriority`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIFocusGroupPriority")
)]
pub struct UiFocusGroupPriority {
    pub(crate) absent: Absent,
}

impl Clone for UiFocusGroupPriority {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFocusGroupPriority {
    /// `UIKit.UIFocusGroupPriority.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: isize) -> UiFocusGroupPriority {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIFocusGroupPriority.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> UiFocusGroupPriority {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIFocusGroupPriority.ignored`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ignored"))]
    pub fn ignored(platform: Platform) -> UiFocusGroupPriority {
        platform.never()
    }

    /// `UIKit.UIFocusGroupPriority.previouslyFocused`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "previouslyFocused"))]
    pub fn previously_focused(platform: Platform) -> UiFocusGroupPriority {
        platform.never()
    }

    /// `UIKit.UIFocusGroupPriority.prioritized`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "prioritized"))]
    pub fn prioritized(platform: Platform) -> UiFocusGroupPriority {
        platform.never()
    }

    /// `UIKit.UIFocusGroupPriority.currentlyFocused`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "currentlyFocused"))]
    pub fn currently_focused(platform: Platform) -> UiFocusGroupPriority {
        platform.never()
    }
}
