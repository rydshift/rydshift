// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSHapticFeedbackManager`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSHapticFeedbackManager")
)]
pub struct NsHapticFeedbackManager {
    pub(crate) absent: Absent,
}

impl Clone for NsHapticFeedbackManager {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsHapticFeedbackManager {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSHapticFeedbackManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsHapticFeedbackManager> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsHapticFeedbackManager) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsHapticFeedbackManager {
    /// `AppKit.NSHapticFeedbackManager.defaultPerformer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultPerformer"))]
    pub fn default_performer(platform: Platform) -> AnyNsHapticFeedbackPerformer {
        platform.never()
    }

    /// `AppKit.NSHapticFeedbackManager.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsHapticFeedbackManager {
        platform.never()
    }
}

/// `AppKit.NSHapticFeedbackManager.FeedbackPattern`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSHapticFeedbackManager.FeedbackPattern")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsHapticFeedbackManagerFeedbackPattern(pub isize);

impl NsHapticFeedbackManagerFeedbackPattern {
    /// `AppKit.NSHapticFeedbackManager.FeedbackPattern.generic`.
    pub const GENERIC: NsHapticFeedbackManagerFeedbackPattern =
        NsHapticFeedbackManagerFeedbackPattern(0);

    /// `AppKit.NSHapticFeedbackManager.FeedbackPattern.alignment`.
    pub const ALIGNMENT: NsHapticFeedbackManagerFeedbackPattern =
        NsHapticFeedbackManagerFeedbackPattern(1);

    /// `AppKit.NSHapticFeedbackManager.FeedbackPattern.levelChange`.
    pub const LEVEL_CHANGE: NsHapticFeedbackManagerFeedbackPattern =
        NsHapticFeedbackManagerFeedbackPattern(2);
}

/// `AppKit.NSHapticFeedbackManager.PerformanceTime`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSHapticFeedbackManager.PerformanceTime")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsHapticFeedbackManagerPerformanceTime(pub usize);

impl NsHapticFeedbackManagerPerformanceTime {
    /// `AppKit.NSHapticFeedbackManager.PerformanceTime.default`.
    pub const DEFAULT: NsHapticFeedbackManagerPerformanceTime =
        NsHapticFeedbackManagerPerformanceTime(0);

    /// `AppKit.NSHapticFeedbackManager.PerformanceTime.now`.
    pub const NOW: NsHapticFeedbackManagerPerformanceTime =
        NsHapticFeedbackManagerPerformanceTime(1);

    /// `AppKit.NSHapticFeedbackManager.PerformanceTime.drawCompleted`.
    pub const DRAW_COMPLETED: NsHapticFeedbackManagerPerformanceTime =
        NsHapticFeedbackManagerPerformanceTime(2);
}

/// `any AppKit.NSHapticFeedbackPerformer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSHapticFeedbackPerformer")
)]
pub struct AnyNsHapticFeedbackPerformer {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsHapticFeedbackPerformer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsHapticFeedbackPerformer {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsHapticFeedbackPerformer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSHelpManager`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSHelpManager", main_actor)
)]
pub struct NsHelpManager {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsHelpManager {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsHelpManager {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSHelpManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsHelpManager> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsHelpManager) -> bool {
        let _ = other;
        match self.absent {}
    }
}
