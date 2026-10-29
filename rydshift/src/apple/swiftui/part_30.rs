// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Ellipse {
    /// `SwiftUICore.Ellipse.path(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "path(in:)"))]
    pub fn path(&self, rect: CgRect) -> Path {
        let _ = rect;
        match self.absent {}
    }

    /// `SwiftUICore.Ellipse.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Ellipse {
        platform.never()
    }
}

/// `SwiftUICore.EllipticalGradient`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.EllipticalGradient")
)]
pub struct EllipticalGradient {
    pub(crate) absent: Absent,
}

impl Clone for EllipticalGradient {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl EllipticalGradient {
    /// `SwiftUICore.EllipticalGradient.init(gradient:center:startRadiusFraction:endRadiusFraction:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(gradient:center:startRadiusFraction:endRadiusFraction:)"
        )
    )]
    pub fn with_gradient_center_start_radius_fraction_end_radius_fraction(
        platform: Platform,
        gradient: &Gradient,
        center: &UnitPoint,
        start_radius_fraction: f64,
        end_radius_fraction: f64,
    ) -> EllipticalGradient {
        let _ = (gradient, center, start_radius_fraction, end_radius_fraction);
        platform.never()
    }

    /// `SwiftUICore.EllipticalGradient.init(colors:center:startRadiusFraction:endRadiusFraction:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(colors:center:startRadiusFraction:endRadiusFraction:)")
    )]
    pub fn with_colors_center_start_radius_fraction_end_radius_fraction(
        platform: Platform,
        colors: &[&Color],
        center: &UnitPoint,
        start_radius_fraction: f64,
        end_radius_fraction: f64,
    ) -> EllipticalGradient {
        let _ = (colors, center, start_radius_fraction, end_radius_fraction);
        platform.never()
    }

    /// `SwiftUICore.EllipticalGradient.init(stops:center:startRadiusFraction:endRadiusFraction:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(stops:center:startRadiusFraction:endRadiusFraction:)")
    )]
    pub fn with_stops_center_start_radius_fraction_end_radius_fraction(
        platform: Platform,
        stops: &[&GradientStop],
        center: &UnitPoint,
        start_radius_fraction: f64,
        end_radius_fraction: f64,
    ) -> EllipticalGradient {
        let _ = (stops, center, start_radius_fraction, end_radius_fraction);
        platform.never()
    }
}

/// `SwiftUICore.EmptyAnimatableData`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.EmptyAnimatableData")
)]
pub struct EmptyAnimatableData {
    pub(crate) absent: Absent,
}

impl Clone for EmptyAnimatableData {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl EmptyAnimatableData {
    /// `SwiftUICore.EmptyAnimatableData.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> EmptyAnimatableData {
        platform.never()
    }

    /// `SwiftUICore.EmptyAnimatableData.zero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zero"))]
    pub fn zero(platform: Platform) -> EmptyAnimatableData {
        platform.never()
    }

    /// `SwiftUICore.EmptyAnimatableData.scale(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scale(by:)"))]
    pub fn scale(&mut self, rhs: f64) {
        let _ = rhs;
        match self.absent {}
    }

    /// `SwiftUICore.EmptyAnimatableData.magnitudeSquared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnitudeSquared"))]
    pub fn magnitude_squared(&self) -> f64 {
        match self.absent {}
    }
}

/// `SwiftUI.EmptyCommands`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.EmptyCommands"))]
pub struct EmptyCommands {
    pub(crate) absent: Absent,
}

impl Clone for EmptyCommands {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl EmptyCommands {
    /// `SwiftUI.EmptyCommands.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> EmptyCommands {
        platform.never()
    }
}

/// `SwiftUICore.EmptyHoverEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUICore.EmptyHoverEffect",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct EmptyHoverEffect {
    pub(crate) absent: Absent,
}

impl Clone for EmptyHoverEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.EmptyMatchedTransitionSourceConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.EmptyMatchedTransitionSourceConfiguration")
)]
pub struct EmptyMatchedTransitionSourceConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for EmptyMatchedTransitionSourceConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUICore.EmptyModifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.EmptyModifier")
)]
pub struct EmptyModifier {
    pub(crate) absent: Absent,
}

impl Clone for EmptyModifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl EmptyModifier {
    /// `SwiftUICore.EmptyModifier.identity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identity"))]
    pub fn identity(platform: Platform) -> EmptyModifier {
        platform.never()
    }

    /// `SwiftUICore.EmptyModifier.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> EmptyModifier {
        platform.never()
    }
}

/// `SwiftUICore.EmptyView`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.EmptyView"))]
pub struct EmptyView {
    pub(crate) absent: Absent,
}

impl Clone for EmptyView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
