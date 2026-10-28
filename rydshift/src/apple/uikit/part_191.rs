// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiFocusGuide {
    /// `UIKit.UIFocusGuide.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIFocusGuide.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFocusGuide.preferredFocusEnvironments`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredFocusEnvironments")
    )]
    pub fn preferred_focus_environments(&self) -> Option<Vec<AnyUiFocusEnvironment>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIFocusGuide.preferredFocusEnvironments`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredFocusEnvironments", set)
    )]
    pub fn set_preferred_focus_environments(&self, value: Option<&[&AnyUiFocusEnvironment]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFocusGuide.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiFocusGuide> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIFocusGuide.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiFocusGuide {
        main.never()
    }
}

/// `UIKit.UIFocusHaloEffect`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIFocusHaloEffect"))]
pub struct UiFocusHaloEffect {
    pub(crate) absent: Absent,
}

impl Clone for UiFocusHaloEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFocusHaloEffect {
    /// The value as a `UIKit.UIFocusEffect`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_focus_effect(&self) -> UiFocusEffect {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFocusHaloEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFocusHaloEffect> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFocusHaloEffect) -> bool {
        let _ = other;
        match self.absent {}
    }
}
