// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl SelectionShapeStyle {
    /// `SwiftUI.SelectionShapeStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> SelectionShapeStyle {
        platform.never()
    }
}

/// `SwiftUI.SensoryFeedback`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.SensoryFeedback"))]
pub struct SensoryFeedback {
    pub(crate) absent: Absent,
}

impl Clone for SensoryFeedback {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SensoryFeedback {
    /// `SwiftUI.SensoryFeedback.success`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "success"))]
    pub fn success(platform: Platform) -> SensoryFeedback {
        platform.never()
    }

    /// `SwiftUI.SensoryFeedback.warning`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "warning"))]
    pub fn warning(platform: Platform) -> SensoryFeedback {
        platform.never()
    }

    /// `SwiftUI.SensoryFeedback.error`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "error"))]
    pub fn error(platform: Platform) -> SensoryFeedback {
        platform.never()
    }

    /// `SwiftUI.SensoryFeedback.selection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "selection"))]
    pub fn selection(platform: Platform) -> SensoryFeedback {
        platform.never()
    }

    /// `SwiftUI.SensoryFeedback.increase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "increase"))]
    pub fn increase(platform: Platform) -> SensoryFeedback {
        platform.never()
    }

    /// `SwiftUI.SensoryFeedback.decrease`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "decrease"))]
    pub fn decrease(platform: Platform) -> SensoryFeedback {
        platform.never()
    }

    /// `SwiftUI.SensoryFeedback.start`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "start"))]
    pub fn start(platform: Platform) -> SensoryFeedback {
        platform.never()
    }

    /// `SwiftUI.SensoryFeedback.stop`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "stop"))]
    pub fn stop(platform: Platform) -> SensoryFeedback {
        platform.never()
    }

    /// `SwiftUI.SensoryFeedback.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alignment"))]
    pub fn alignment(platform: Platform) -> SensoryFeedback {
        platform.never()
    }

    /// `SwiftUI.SensoryFeedback.levelChange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "levelChange"))]
    pub fn level_change(platform: Platform) -> SensoryFeedback {
        platform.never()
    }
}

impl SensoryFeedback {
    /// `SwiftUI.SensoryFeedback.pathComplete`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pathComplete"))]
    pub fn path_complete(platform: Platform) -> SensoryFeedback {
        platform.never()
    }

    /// `SwiftUI.SensoryFeedback.impact`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "impact"))]
    pub fn impact(platform: Platform) -> SensoryFeedback {
        platform.never()
    }

    /// `SwiftUI.SensoryFeedback.impact(weight:intensity:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "impact(weight:intensity:)")
    )]
    pub fn impact_weight_intensity(
        platform: Platform,
        weight: &SensoryFeedbackWeight,
        intensity: f64,
    ) -> SensoryFeedback {
        let _ = (weight, intensity);
        platform.never()
    }

    /// `SwiftUI.SensoryFeedback.impact(flexibility:intensity:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "impact(flexibility:intensity:)")
    )]
    pub fn impact_flexibility_intensity(
        platform: Platform,
        flexibility: &SensoryFeedbackFlexibility,
        intensity: f64,
    ) -> SensoryFeedback {
        let _ = (flexibility, intensity);
        platform.never()
    }
}

/// `SwiftUI.SensoryFeedback.Flexibility`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SensoryFeedback.Flexibility")
)]
pub struct SensoryFeedbackFlexibility {
    pub(crate) absent: Absent,
}

impl Clone for SensoryFeedbackFlexibility {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SensoryFeedbackFlexibility {
    /// `SwiftUI.SensoryFeedback.Flexibility.rigid`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rigid"))]
    pub fn rigid(platform: Platform) -> SensoryFeedbackFlexibility {
        platform.never()
    }

    /// `SwiftUI.SensoryFeedback.Flexibility.solid`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "solid"))]
    pub fn solid(platform: Platform) -> SensoryFeedbackFlexibility {
        platform.never()
    }

    /// `SwiftUI.SensoryFeedback.Flexibility.soft`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "soft"))]
    pub fn soft(platform: Platform) -> SensoryFeedbackFlexibility {
        platform.never()
    }
}

/// `SwiftUI.SensoryFeedback.Weight`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SensoryFeedback.Weight")
)]
pub struct SensoryFeedbackWeight {
    pub(crate) absent: Absent,
}

impl Clone for SensoryFeedbackWeight {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SensoryFeedbackWeight {
    /// `SwiftUI.SensoryFeedback.Weight.light`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "light"))]
    pub fn light(platform: Platform) -> SensoryFeedbackWeight {
        platform.never()
    }

    /// `SwiftUI.SensoryFeedback.Weight.medium`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "medium"))]
    pub fn medium(platform: Platform) -> SensoryFeedbackWeight {
        platform.never()
    }

    /// `SwiftUI.SensoryFeedback.Weight.heavy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "heavy"))]
    pub fn heavy(platform: Platform) -> SensoryFeedbackWeight {
        platform.never()
    }
}

/// `SwiftUICore.SeparatorShapeStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.SeparatorShapeStyle")
)]
pub struct SeparatorShapeStyle {
    pub(crate) absent: Absent,
}

impl Clone for SeparatorShapeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SeparatorShapeStyle {
    /// `SwiftUICore.SeparatorShapeStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> SeparatorShapeStyle {
        platform.never()
    }
}
