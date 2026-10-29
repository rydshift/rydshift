// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl StrokeStyle {
    /// `SwiftUI.StrokeStyle.lineWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineWidth"))]
    pub fn line_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.StrokeStyle.lineWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineWidth", set))]
    pub fn set_line_width(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.StrokeStyle.lineCap`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineCap"))]
    pub fn line_cap(&self) -> CgLineCap {
        match self.absent {}
    }

    /// Sets `SwiftUI.StrokeStyle.lineCap`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineCap", set))]
    pub fn set_line_cap(&mut self, value: CgLineCap) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.StrokeStyle.lineJoin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineJoin"))]
    pub fn line_join(&self) -> CgLineJoin {
        match self.absent {}
    }

    /// Sets `SwiftUI.StrokeStyle.lineJoin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineJoin", set))]
    pub fn set_line_join(&mut self, value: CgLineJoin) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.StrokeStyle.miterLimit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "miterLimit"))]
    pub fn miter_limit(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.StrokeStyle.miterLimit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "miterLimit", set))]
    pub fn set_miter_limit(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.StrokeStyle.dashPhase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dashPhase"))]
    pub fn dash_phase(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.StrokeStyle.dashPhase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dashPhase", set))]
    pub fn set_dash_phase(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl StrokeStyle {
    /// `SwiftUI.StrokeStyle.init(lineWidth:lineCap:lineJoin:miterLimit:dash:dashPhase:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(lineWidth:lineCap:lineJoin:miterLimit:dash:dashPhase:)",
            measured = "dash"
        )
    )]
    pub fn with_line_width_line_cap_line_join_miter_limit_dash_dash_phase(
        platform: Platform,
        line_width: f64,
        line_cap: CgLineCap,
        line_join: CgLineJoin,
        miter_limit: f64,
        dash: &[f64],
        dash_phase: f64,
    ) -> StrokeStyle {
        let _ = (
            line_width,
            line_cap,
            line_join,
            miter_limit,
            dash,
            dash_phase,
        );
        platform.never()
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

impl SubmitLabel {
    /// `SwiftUI.SubmitLabel.done`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "done"))]
    pub fn done(platform: Platform) -> SubmitLabel {
        platform.never()
    }

    /// `SwiftUI.SubmitLabel.go`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "go"))]
    pub fn go(platform: Platform) -> SubmitLabel {
        platform.never()
    }

    /// `SwiftUI.SubmitLabel.send`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "send"))]
    pub fn send(platform: Platform) -> SubmitLabel {
        platform.never()
    }

    /// `SwiftUI.SubmitLabel.join`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "join"))]
    pub fn join(platform: Platform) -> SubmitLabel {
        platform.never()
    }

    /// `SwiftUI.SubmitLabel.route`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "route"))]
    pub fn route(platform: Platform) -> SubmitLabel {
        platform.never()
    }

    /// `SwiftUI.SubmitLabel.search`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "search"))]
    pub fn search(platform: Platform) -> SubmitLabel {
        platform.never()
    }

    /// `SwiftUI.SubmitLabel.return`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "return"))]
    pub fn return_(platform: Platform) -> SubmitLabel {
        platform.never()
    }

    /// `SwiftUI.SubmitLabel.next`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "next"))]
    pub fn next(platform: Platform) -> SubmitLabel {
        platform.never()
    }

    /// `SwiftUI.SubmitLabel.continue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "continue"))]
    pub fn continue_(platform: Platform) -> SubmitLabel {
        platform.never()
    }
}

/// `SwiftUI.SubmitTriggers`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.SubmitTriggers"))]
pub struct SubmitTriggers {
    pub(crate) absent: Absent,
}

impl Clone for SubmitTriggers {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SubmitTriggers {
    /// `SwiftUI.SubmitTriggers.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.SubmitTriggers.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> SubmitTriggers {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.SubmitTriggers.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "text"))]
    pub fn text(platform: Platform) -> SubmitTriggers {
        platform.never()
    }

    /// `SwiftUI.SubmitTriggers.search`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "search"))]
    pub fn search(platform: Platform) -> SubmitTriggers {
        platform.never()
    }
}
