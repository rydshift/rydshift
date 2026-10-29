// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl PencilDoubleTapGestureValue {
    /// `SwiftUI.PencilDoubleTapGestureValue.hoverPose`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hoverPose"))]
    pub fn hover_pose(&self) -> Option<PencilHoverPose> {
        match self.absent {}
    }

    /// `SwiftUI.PencilDoubleTapGestureValue.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.PencilHoverPose`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.PencilHoverPose"))]
pub struct PencilHoverPose {
    pub(crate) absent: Absent,
}

impl Clone for PencilHoverPose {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PencilHoverPose {
    /// `SwiftUI.PencilHoverPose.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location"))]
    pub fn location(&self) -> CgPoint {
        match self.absent {}
    }

    /// `SwiftUI.PencilHoverPose.anchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "anchor"))]
    pub fn anchor(&self) -> UnitPoint {
        match self.absent {}
    }

    /// `SwiftUI.PencilHoverPose.zDistance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zDistance"))]
    pub fn z_distance(&self) -> f64 {
        match self.absent {}
    }

    /// `SwiftUI.PencilHoverPose.altitude`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "altitude"))]
    pub fn altitude(&self) -> Angle {
        match self.absent {}
    }

    /// `SwiftUI.PencilHoverPose.azimuth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "azimuth"))]
    pub fn azimuth(&self) -> Angle {
        match self.absent {}
    }

    /// `SwiftUI.PencilHoverPose.roll`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "roll"))]
    pub fn roll(&self) -> Angle {
        match self.absent {}
    }

    /// `SwiftUI.PencilHoverPose.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.PencilPreferredAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PencilPreferredAction")
)]
pub struct PencilPreferredAction {
    pub(crate) absent: Absent,
}

impl Clone for PencilPreferredAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PencilPreferredAction {
    /// `SwiftUI.PencilPreferredAction.switchEraser`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "switchEraser"))]
    pub fn switch_eraser(platform: Platform) -> PencilPreferredAction {
        platform.never()
    }

    /// `SwiftUI.PencilPreferredAction.switchPrevious`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "switchPrevious"))]
    pub fn switch_previous(platform: Platform) -> PencilPreferredAction {
        platform.never()
    }

    /// `SwiftUI.PencilPreferredAction.showColorPalette`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "showColorPalette"))]
    pub fn show_color_palette(platform: Platform) -> PencilPreferredAction {
        platform.never()
    }

    /// `SwiftUI.PencilPreferredAction.showInkAttributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "showInkAttributes"))]
    pub fn show_ink_attributes(platform: Platform) -> PencilPreferredAction {
        platform.never()
    }

    /// `SwiftUI.PencilPreferredAction.showContextualPalette`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showContextualPalette")
    )]
    pub fn show_contextual_palette(platform: Platform) -> PencilPreferredAction {
        platform.never()
    }

    /// `SwiftUI.PencilPreferredAction.runSystemShortcut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "runSystemShortcut"))]
    pub fn run_system_shortcut(platform: Platform) -> PencilPreferredAction {
        platform.never()
    }

    /// `SwiftUI.PencilPreferredAction.ignore`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ignore"))]
    pub fn ignore(platform: Platform) -> PencilPreferredAction {
        platform.never()
    }

    /// `SwiftUI.PencilPreferredAction.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.PencilSqueezeGestureValue`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PencilSqueezeGestureValue")
)]
pub struct PencilSqueezeGestureValue {
    pub(crate) absent: Absent,
}

impl Clone for PencilSqueezeGestureValue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PencilSqueezeGestureValue {
    /// `SwiftUI.PencilSqueezeGestureValue.hoverPose`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hoverPose"))]
    pub fn hover_pose(&self) -> Option<PencilHoverPose> {
        match self.absent {}
    }

    /// `SwiftUI.PencilSqueezeGestureValue.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUICore.PeriodicTimelineSchedule`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.PeriodicTimelineSchedule")
)]
pub struct PeriodicTimelineSchedule {
    pub(crate) absent: Absent,
}

impl Clone for PeriodicTimelineSchedule {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PeriodicTimelineSchedule {
    /// `SwiftUICore.PeriodicTimelineSchedule.init(from:by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(from:by:)"))]
    pub fn with_from_by(
        platform: Platform,
        start_date: &Date,
        interval: f64,
    ) -> PeriodicTimelineSchedule {
        let _ = (start_date, interval);
        platform.never()
    }

    /// `SwiftUICore.PeriodicTimelineSchedule.entries(from:mode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "entries(from:mode:)"))]
    pub fn entries(
        &self,
        start_date: &Date,
        mode: TimelineScheduleMode,
    ) -> PeriodicTimelineScheduleEntries {
        let _ = (start_date, mode);
        match self.absent {}
    }
}
