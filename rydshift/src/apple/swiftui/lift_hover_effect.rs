// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.LiftHoverEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.LiftHoverEffect",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct LiftHoverEffect {
    pub(crate) absent: Absent,
}

impl Clone for LiftHoverEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LiftHoverEffect {
    /// `SwiftUI.LiftHoverEffect.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> LiftHoverEffect {
        platform.never()
    }
}

/// `SwiftUI.LimitedAvailabilityConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.LimitedAvailabilityConfiguration")
)]
pub struct LimitedAvailabilityConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for LimitedAvailabilityConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.LinearCapacityGaugeStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.LinearCapacityGaugeStyle")
)]
pub struct LinearCapacityGaugeStyle {
    pub(crate) absent: Absent,
}

impl Clone for LinearCapacityGaugeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LinearCapacityGaugeStyle {
    /// `SwiftUI.LinearCapacityGaugeStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> LinearCapacityGaugeStyle {
        main.never()
    }
}

/// `SwiftUICore.LinearGradient`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.LinearGradient")
)]
pub struct LinearGradient {
    pub(crate) absent: Absent,
}

impl Clone for LinearGradient {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LinearGradient {
    /// `SwiftUICore.LinearGradient.init(gradient:startPoint:endPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(gradient:startPoint:endPoint:)")
    )]
    pub fn with_gradient_start_point_end_point(
        platform: Platform,
        gradient: &Gradient,
        start_point: &UnitPoint,
        end_point: &UnitPoint,
    ) -> LinearGradient {
        let _ = (gradient, start_point, end_point);
        platform.never()
    }

    /// `SwiftUICore.LinearGradient.init(colors:startPoint:endPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(colors:startPoint:endPoint:)")
    )]
    pub fn with_colors_start_point_end_point(
        platform: Platform,
        colors: &[&Color],
        start_point: &UnitPoint,
        end_point: &UnitPoint,
    ) -> LinearGradient {
        let _ = (colors, start_point, end_point);
        platform.never()
    }

    /// `SwiftUICore.LinearGradient.init(stops:startPoint:endPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(stops:startPoint:endPoint:)")
    )]
    pub fn with_stops_start_point_end_point(
        platform: Platform,
        stops: &[&GradientStop],
        start_point: &UnitPoint,
        end_point: &UnitPoint,
    ) -> LinearGradient {
        let _ = (stops, start_point, end_point);
        platform.never()
    }
}

/// `SwiftUI.LinearProgressViewStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.LinearProgressViewStyle")
)]
pub struct LinearProgressViewStyle {
    pub(crate) absent: Absent,
}

impl Clone for LinearProgressViewStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LinearProgressViewStyle {
    /// `SwiftUI.LinearProgressViewStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> LinearProgressViewStyle {
        platform.never()
    }
}

/// `SwiftUI.LinkButtonStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.LinkButtonStyle", available = "macOS 15.0")
)]
pub struct LinkButtonStyle {
    pub(crate) absent: Absent,
}

impl Clone for LinkButtonStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LinkButtonStyle {
    /// `SwiftUI.LinkButtonStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> LinkButtonStyle {
        platform.never()
    }
}

/// `SwiftUI.LinkShapeStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.LinkShapeStyle"))]
pub struct LinkShapeStyle {
    pub(crate) absent: Absent,
}

impl Clone for LinkShapeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LinkShapeStyle {
    /// `SwiftUI.LinkShapeStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> LinkShapeStyle {
        platform.never()
    }
}

/// `SwiftUI.ListItemTint`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ListItemTint"))]
pub struct ListItemTint {
    pub(crate) absent: Absent,
}

impl Clone for ListItemTint {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
