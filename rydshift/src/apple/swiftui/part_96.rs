// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl SpringLoadingBehavior {
    /// `SwiftUI.SpringLoadingBehavior.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> SpringLoadingBehavior {
        platform.never()
    }

    /// `SwiftUI.SpringLoadingBehavior.enabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "enabled"))]
    pub fn enabled(platform: Platform) -> SpringLoadingBehavior {
        platform.never()
    }

    /// `SwiftUI.SpringLoadingBehavior.disabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "disabled"))]
    pub fn disabled(platform: Platform) -> SpringLoadingBehavior {
        platform.never()
    }

    /// `SwiftUI.SpringLoadingBehavior.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.SquareBorderTextFieldStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.SquareBorderTextFieldStyle",
        available = "macOS 15.0"
    )
)]
pub struct SquareBorderTextFieldStyle {
    pub(crate) absent: Absent,
}

impl Clone for SquareBorderTextFieldStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SquareBorderTextFieldStyle {
    /// `SwiftUI.SquareBorderTextFieldStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> SquareBorderTextFieldStyle {
        platform.never()
    }
}

/// `SwiftUI.StepperFieldDatePickerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.StepperFieldDatePickerStyle",
        available = "macOS 15.0"
    )
)]
pub struct StepperFieldDatePickerStyle {
    pub(crate) absent: Absent,
}

impl Clone for StepperFieldDatePickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl StepperFieldDatePickerStyle {
    /// `SwiftUI.StepperFieldDatePickerStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> StepperFieldDatePickerStyle {
        platform.never()
    }
}

/// `SwiftUICore.StrokeStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.StrokeStyle"))]
pub struct StrokeStyle {
    pub(crate) absent: Absent,
}

impl Clone for StrokeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl StrokeStyle {
    /// `SwiftUICore.StrokeStyle.lineWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineWidth"))]
    pub fn line_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.StrokeStyle.lineWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineWidth", set))]
    pub fn set_line_width(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.StrokeStyle.lineCap`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineCap"))]
    pub fn line_cap(&self) -> CgLineCap {
        match self.absent {}
    }

    /// Sets `SwiftUICore.StrokeStyle.lineCap`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineCap", set))]
    pub fn set_line_cap(&mut self, value: CgLineCap) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.StrokeStyle.lineJoin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineJoin"))]
    pub fn line_join(&self) -> CgLineJoin {
        match self.absent {}
    }

    /// Sets `SwiftUICore.StrokeStyle.lineJoin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineJoin", set))]
    pub fn set_line_join(&mut self, value: CgLineJoin) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.StrokeStyle.miterLimit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "miterLimit"))]
    pub fn miter_limit(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.StrokeStyle.miterLimit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "miterLimit", set))]
    pub fn set_miter_limit(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.StrokeStyle.dashPhase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dashPhase"))]
    pub fn dash_phase(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.StrokeStyle.dashPhase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dashPhase", set))]
    pub fn set_dash_phase(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.SubmitLabel`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.SubmitLabel"))]
pub struct SubmitLabel {
    pub(crate) absent: Absent,
}

impl Clone for SubmitLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
