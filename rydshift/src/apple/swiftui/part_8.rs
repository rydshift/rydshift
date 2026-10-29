// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Animation {
    /// `SwiftUICore.Animation.bouncy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bouncy"))]
    pub fn bouncy(platform: Platform) -> Animation {
        platform.never()
    }

    /// `SwiftUICore.Animation.bouncy(duration:extraBounce:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "bouncy(duration:extraBounce:)")
    )]
    pub fn bouncy_duration_extra_bounce(
        platform: Platform,
        duration: f64,
        extra_bounce: f64,
    ) -> Animation {
        let _ = (duration, extra_bounce);
        platform.never()
    }

    /// `SwiftUICore.Animation.easeInOut(duration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "easeInOut(duration:)"))]
    pub fn ease_in_out_duration(platform: Platform, duration: f64) -> Animation {
        let _ = duration;
        platform.never()
    }

    /// `SwiftUICore.Animation.easeInOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "easeInOut"))]
    pub fn ease_in_out(platform: Platform) -> Animation {
        platform.never()
    }

    /// `SwiftUICore.Animation.easeIn(duration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "easeIn(duration:)"))]
    pub fn ease_in_duration(platform: Platform, duration: f64) -> Animation {
        let _ = duration;
        platform.never()
    }

    /// `SwiftUICore.Animation.easeIn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "easeIn"))]
    pub fn ease_in(platform: Platform) -> Animation {
        platform.never()
    }

    /// `SwiftUICore.Animation.easeOut(duration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "easeOut(duration:)"))]
    pub fn ease_out_duration(platform: Platform, duration: f64) -> Animation {
        let _ = duration;
        platform.never()
    }

    /// `SwiftUICore.Animation.easeOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "easeOut"))]
    pub fn ease_out(platform: Platform) -> Animation {
        platform.never()
    }

    /// `SwiftUICore.Animation.linear(duration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "linear(duration:)"))]
    pub fn linear_duration(platform: Platform, duration: f64) -> Animation {
        let _ = duration;
        platform.never()
    }

    /// `SwiftUICore.Animation.linear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "linear"))]
    pub fn linear(platform: Platform) -> Animation {
        platform.never()
    }
}

impl Animation {
    /// `SwiftUICore.Animation.timingCurve(_:_:_:_:duration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "timingCurve(_:_:_:_:duration:)")
    )]
    pub fn timing_curve_duration_f64_f64_f64_f64(
        platform: Platform,
        p_1_x: f64,
        p_1_y: f64,
        p_2_x: f64,
        p_2_y: f64,
        duration: f64,
    ) -> Animation {
        let _ = (p_1_x, p_1_y, p_2_x, p_2_y, duration);
        platform.never()
    }

    /// `SwiftUICore.Animation.repeatCount(_:autoreverses:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "repeatCount(_:autoreverses:)")
    )]
    pub fn repeat_count(&self, repeat_count: isize, autoreverses: bool) -> Animation {
        let _ = (repeat_count, autoreverses);
        match self.absent {}
    }

    /// `SwiftUICore.Animation.repeatForever(autoreverses:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "repeatForever(autoreverses:)")
    )]
    pub fn repeat_forever(&self, autoreverses: bool) -> Animation {
        let _ = autoreverses;
        match self.absent {}
    }

    /// `SwiftUICore.Animation.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.Animation.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `SwiftUICore.Animation.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `SwiftUICore.AnimationCompletionCriteria`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.AnimationCompletionCriteria")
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
    /// `SwiftUICore.AnimationCompletionCriteria.logicallyComplete`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "logicallyComplete"))]
    pub fn logically_complete(platform: Platform) -> AnimationCompletionCriteria {
        platform.never()
    }

    /// `SwiftUICore.AnimationCompletionCriteria.removed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "removed"))]
    pub fn removed(platform: Platform) -> AnimationCompletionCriteria {
        platform.never()
    }

    /// `SwiftUICore.AnimationCompletionCriteria.hashValue`.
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
