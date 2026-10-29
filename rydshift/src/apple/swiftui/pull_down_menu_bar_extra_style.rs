// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.PullDownMenuBarExtraStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.PullDownMenuBarExtraStyle",
        available = "macOS 15.0"
    )
)]
pub struct PullDownMenuBarExtraStyle {
    pub(crate) absent: Absent,
}

impl Clone for PullDownMenuBarExtraStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PullDownMenuBarExtraStyle {
    /// `SwiftUI.PullDownMenuBarExtraStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> PullDownMenuBarExtraStyle {
        platform.never()
    }
}

/// `SwiftUI.PushTransition`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.PushTransition"))]
pub struct PushTransition {
    pub(crate) absent: Absent,
}

impl Clone for PushTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PushTransition {
    /// `SwiftUI.PushTransition.edge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "edge"))]
    pub fn edge(&self) -> Edge {
        match self.absent {}
    }

    /// Sets `SwiftUI.PushTransition.edge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "edge", set))]
    pub fn set_edge(&mut self, value: Edge) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.PushTransition.init(edge:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(edge:)"))]
    pub fn with_edge(platform: Platform, edge: Edge) -> PushTransition {
        let _ = edge;
        platform.never()
    }

    /// `SwiftUI.PushTransition.body(content:phase:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "body(content:phase:)", main_actor)
    )]
    pub fn body(
        &self,
        main: MainThread,
        content: &PlaceholderContentView<PushTransition>,
        phase: TransitionPhase,
    ) -> SomeView {
        let _ = (content, phase);
        main.never()
    }
}

/// `SwiftUI.RadialGradient`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.RadialGradient"))]
pub struct RadialGradient {
    pub(crate) absent: Absent,
}

impl Clone for RadialGradient {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.RadialGradient` to `SwiftUI.View`.
impl View for RadialGradient {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

impl RadialGradient {
    /// `SwiftUI.RadialGradient.init(gradient:center:startRadius:endRadius:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(gradient:center:startRadius:endRadius:)")
    )]
    pub fn with_gradient_center_start_radius_end_radius(
        platform: Platform,
        gradient: &Gradient,
        center: &UnitPoint,
        start_radius: f64,
        end_radius: f64,
    ) -> RadialGradient {
        let _ = (gradient, center, start_radius, end_radius);
        platform.never()
    }

    /// `SwiftUI.RadialGradient.init(colors:center:startRadius:endRadius:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(colors:center:startRadius:endRadius:)")
    )]
    pub fn with_colors_center_start_radius_end_radius(
        platform: Platform,
        colors: &[&Color],
        center: &UnitPoint,
        start_radius: f64,
        end_radius: f64,
    ) -> RadialGradient {
        let _ = (colors, center, start_radius, end_radius);
        platform.never()
    }

    /// `SwiftUI.RadialGradient.init(stops:center:startRadius:endRadius:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(stops:center:startRadius:endRadius:)")
    )]
    pub fn with_stops_center_start_radius_end_radius(
        platform: Platform,
        stops: &[&GradientStop],
        center: &UnitPoint,
        start_radius: f64,
        end_radius: f64,
    ) -> RadialGradient {
        let _ = (stops, center, start_radius, end_radius);
        platform.never()
    }
}

/// `SwiftUI.RadioGroupPickerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.RadioGroupPickerStyle", available = "macOS 15.0")
)]
pub struct RadioGroupPickerStyle {
    pub(crate) absent: Absent,
}

impl Clone for RadioGroupPickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl RadioGroupPickerStyle {
    /// `SwiftUI.RadioGroupPickerStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> RadioGroupPickerStyle {
        platform.never()
    }
}

/// `SwiftUI.Rectangle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Rectangle"))]
pub struct Rectangle {
    pub(crate) absent: Absent,
}

impl Clone for Rectangle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Rectangle` to `SwiftUI.View`.
impl View for Rectangle {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

impl Rectangle {
    /// `SwiftUI.Rectangle.path(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "path(in:)"))]
    pub fn path(&self, rect: CgRect) -> Path {
        let _ = rect;
        match self.absent {}
    }

    /// `SwiftUI.Rectangle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Rectangle {
        platform.never()
    }
}

/// `SwiftUI.RectangleCornerRadii`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.RectangleCornerRadii")
)]
pub struct RectangleCornerRadii {
    pub(crate) absent: Absent,
}

impl Clone for RectangleCornerRadii {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
