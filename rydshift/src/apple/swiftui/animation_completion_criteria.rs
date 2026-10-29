// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.AnimationCompletionCriteria`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AnimationCompletionCriteria")
)]
pub struct AnimationCompletionCriteria {
    pub(crate) absent: Absent,
}

impl Clone for AnimationCompletionCriteria {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnimationCompletionCriteria {
    /// `SwiftUI.AnimationCompletionCriteria.logicallyComplete`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "logicallyComplete"))]
    pub fn logically_complete(platform: Platform) -> AnimationCompletionCriteria {
        platform.never()
    }

    /// `SwiftUI.AnimationCompletionCriteria.removed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "removed"))]
    pub fn removed(platform: Platform) -> AnimationCompletionCriteria {
        platform.never()
    }

    /// `SwiftUI.AnimationCompletionCriteria.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.AnimationTimelineSchedule`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AnimationTimelineSchedule")
)]
pub struct AnimationTimelineSchedule {
    pub(crate) absent: Absent,
}

impl Clone for AnimationTimelineSchedule {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnimationTimelineSchedule {
    /// `SwiftUI.AnimationTimelineSchedule.init(minimumInterval:paused:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(minimumInterval:paused:)"))]
    pub fn with_minimum_interval_paused(
        platform: Platform,
        minimum_interval: Option<f64>,
        paused: bool,
    ) -> AnimationTimelineSchedule {
        let _ = (minimum_interval, paused);
        platform.never()
    }

    /// `SwiftUI.AnimationTimelineSchedule.entries(from:mode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "entries(from:mode:)"))]
    pub fn entries(
        &self,
        start: &Date,
        mode: TimelineScheduleMode,
    ) -> AnimationTimelineScheduleEntries {
        let _ = (start, mode);
        match self.absent {}
    }
}

/// `SwiftUI.AnimationTimelineSchedule.Entries`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AnimationTimelineSchedule.Entries")
)]
pub struct AnimationTimelineScheduleEntries {
    pub(crate) absent: Absent,
}

impl Clone for AnimationTimelineScheduleEntries {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnimationTimelineScheduleEntries {
    /// `SwiftUI.AnimationTimelineSchedule.Entries.next()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "next()"))]
    pub fn next_(&mut self) -> Option<Date> {
        match self.absent {}
    }
}

/// `SwiftUI.AnyGesture`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.AnyGesture"))]
pub struct AnyGesture<Value> {
    pub(crate) absent: Absent,
    value: PhantomData<Value>,
}

impl<Value> Clone for AnyGesture<Value> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.value;
        match self.absent {}
    }
}

/// `SwiftUI.AnyGradient`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.AnyGradient"))]
pub struct AnyGradient {
    pub(crate) absent: Absent,
}

impl Clone for AnyGradient {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyGradient {
    /// `SwiftUI.AnyGradient.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, gradient: &Gradient) -> AnyGradient {
        let _ = gradient;
        platform.never()
    }

    /// `SwiftUI.AnyGradient.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.AnyGradient.colorSpace(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "colorSpace(_:)"))]
    pub fn color_space(&self, space: &GradientColorSpace) -> AnyGradient {
        let _ = space;
        match self.absent {}
    }
}

/// `SwiftUI.AnyLayout`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.AnyLayout"))]
pub struct AnyLayout {
    pub(crate) absent: Absent,
}

impl Clone for AnyLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyLayout {
    /// `SwiftUI.AnyLayout.makeCache(subviews:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeCache(subviews:)"))]
    pub fn make_cache(&self, subviews: &LayoutSubviews) -> AnyLayoutCache {
        let _ = subviews;
        match self.absent {}
    }
}

/// `SwiftUI.AnyLayout.Cache`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.AnyLayout.Cache"))]
pub struct AnyLayoutCache {
    pub(crate) absent: Absent,
}

impl Clone for AnyLayoutCache {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.AnyScrollTargetBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AnyScrollTargetBehavior")
)]
pub struct AnyScrollTargetBehavior {
    pub(crate) absent: Absent,
}

impl Clone for AnyScrollTargetBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
