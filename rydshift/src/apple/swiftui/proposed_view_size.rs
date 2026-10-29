// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUICore.ProposedViewSize`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.ProposedViewSize")
)]
pub struct ProposedViewSize {
    pub(crate) absent: Absent,
}

impl Clone for ProposedViewSize {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ProposedViewSize {
    /// `SwiftUICore.ProposedViewSize.zero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zero"))]
    pub fn zero(platform: Platform) -> ProposedViewSize {
        platform.never()
    }

    /// `SwiftUICore.ProposedViewSize.unspecified`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unspecified"))]
    pub fn unspecified(platform: Platform) -> ProposedViewSize {
        platform.never()
    }

    /// `SwiftUICore.ProposedViewSize.infinity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "infinity"))]
    pub fn infinity(platform: Platform) -> ProposedViewSize {
        platform.never()
    }

    /// `SwiftUICore.ProposedViewSize.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, size: CgSize) -> ProposedViewSize {
        let _ = size;
        platform.never()
    }

    /// `SwiftUICore.ProposedViewSize.replacingUnspecifiedDimensions(by:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "replacingUnspecifiedDimensions(by:)")
    )]
    pub fn replacing_unspecified_dimensions(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }
}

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

/// `SwiftUICore.PushTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.PushTransition")
)]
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
    /// `SwiftUICore.PushTransition.edge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "edge"))]
    pub fn edge(&self) -> Edge {
        match self.absent {}
    }

    /// Sets `SwiftUICore.PushTransition.edge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "edge", set))]
    pub fn set_edge(&mut self, value: Edge) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.PushTransition.init(edge:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(edge:)"))]
    pub fn with_edge(platform: Platform, edge: Edge) -> PushTransition {
        let _ = edge;
        platform.never()
    }
}

/// `SwiftUICore.RadialGradient`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.RadialGradient")
)]
pub struct RadialGradient {
    pub(crate) absent: Absent,
}

impl Clone for RadialGradient {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl RadialGradient {
    /// `SwiftUICore.RadialGradient.init(gradient:center:startRadius:endRadius:)`.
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

    /// `SwiftUICore.RadialGradient.init(colors:center:startRadius:endRadius:)`.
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

    /// `SwiftUICore.RadialGradient.init(stops:center:startRadius:endRadius:)`.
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

/// `SwiftUICore.Rectangle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Rectangle"))]
pub struct Rectangle {
    pub(crate) absent: Absent,
}

impl Clone for Rectangle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
