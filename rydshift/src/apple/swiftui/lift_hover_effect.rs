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

/// The platform's own conformance of `SwiftUI.LimitedAvailabilityConfiguration` to `SwiftUI.WidgetConfiguration`.
impl WidgetConfiguration for LimitedAvailabilityConfiguration {
    fn body(&self, main: MainThread) -> impl WidgetConfiguration {
        let _ = self.absent;
        main.never::<SomeWidgetConfiguration>()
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

    /// `SwiftUI.LinearCapacityGaugeStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(&self, main: MainThread, configuration: &GaugeStyleConfiguration) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.LinearGradient`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.LinearGradient"))]
pub struct LinearGradient {
    pub(crate) absent: Absent,
}

impl Clone for LinearGradient {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.LinearGradient` to `SwiftUI.View`.
impl View for LinearGradient {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

impl LinearGradient {
    /// `SwiftUI.LinearGradient.init(gradient:startPoint:endPoint:)`.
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

    /// `SwiftUI.LinearGradient.init(colors:startPoint:endPoint:)`.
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

    /// `SwiftUI.LinearGradient.init(stops:startPoint:endPoint:)`.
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

    /// `SwiftUI.LinearProgressViewStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &ProgressViewStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.Link`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Link"))]
pub struct Link<Label: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
}

impl<Label: View> Clone for Link<Label> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.label;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Link` to `SwiftUI.View`.
impl<Label: View> View for Link<Label> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label);
        main.never::<SomeView>()
    }
}
