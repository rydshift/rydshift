// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AnyUiFocusDebuggerOutput {
    /// An object that conforms to `UIKit.UIFocusDebuggerOutput` by `value`'s impl of `UiFocusDebuggerOutput`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiFocusDebuggerOutput>(main: MainThread, value: T) -> AnyUiFocusDebuggerOutput {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIFocusDebuggerOutput`, which a type conforms to through an adapter: `AnyUiFocusDebuggerOutput::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIFocusDebuggerOutput")
)]
pub trait UiFocusDebuggerOutput: Sized + 'static {}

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

/// `any UIKit.UIFocusEnvironment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIFocusEnvironment", main_actor)
)]
pub struct AnyUiFocusEnvironment {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiFocusEnvironment {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiFocusEnvironment {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiFocusEnvironment) -> bool {
        let _ = other;
        match self.absent {}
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

/// `UIKit.UIFocusGuide`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFocusGuide", main_actor)
)]
pub struct UiFocusGuide {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFocusGuide {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFocusGuide {
    /// The value as a `UIKit.UILayoutGuide`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_layout_guide(&self) -> UiLayoutGuide {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFocusGuide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFocusGuide> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFocusGuide) -> bool {
        let _ = other;
        match self.absent {}
    }
}
