// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.EditButton`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.EditButton",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct EditButton {
    pub(crate) absent: Absent,
}

impl Clone for EditButton {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.EditButton` to `SwiftUI.View`.
impl View for EditButton {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

impl EditButton {
    /// `SwiftUI.EditButton.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> EditButton {
        platform.never()
    }
}

/// `SwiftUI.EditableCollectionContent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.EditableCollectionContent")
)]
pub struct EditableCollectionContent<Content, Data> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
    data: PhantomData<Data>,
}

impl<Content, Data> Clone for EditableCollectionContent<Content, Data> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.content, self.data);
        match self.absent {}
    }
}

/// `SwiftUI.Ellipse`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Ellipse"))]
pub struct Ellipse {
    pub(crate) absent: Absent,
}

impl Clone for Ellipse {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Ellipse` to `SwiftUI.View`.
impl View for Ellipse {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

impl Ellipse {
    /// `SwiftUI.Ellipse.path(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "path(in:)"))]
    pub fn path(&self, rect: CgRect) -> Path {
        let _ = rect;
        match self.absent {}
    }

    /// `SwiftUI.Ellipse.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Ellipse {
        platform.never()
    }
}

/// `SwiftUI.EllipticalGradient`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.EllipticalGradient")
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

/// The platform's own conformance of `SwiftUI.EllipticalGradient` to `SwiftUI.View`.
impl View for EllipticalGradient {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

impl EllipticalGradient {
    /// `SwiftUI.EllipticalGradient.init(gradient:center:startRadiusFraction:endRadiusFraction:)`.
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

    /// `SwiftUI.EllipticalGradient.init(colors:center:startRadiusFraction:endRadiusFraction:)`.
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

    /// `SwiftUI.EllipticalGradient.init(stops:center:startRadiusFraction:endRadiusFraction:)`.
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

/// `SwiftUI.EmptyAnimatableData`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.EmptyAnimatableData")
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
    /// `SwiftUI.EmptyAnimatableData.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> EmptyAnimatableData {
        platform.never()
    }

    /// `SwiftUI.EmptyAnimatableData.zero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zero"))]
    pub fn zero(platform: Platform) -> EmptyAnimatableData {
        platform.never()
    }

    /// `SwiftUI.EmptyAnimatableData.scale(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scale(by:)"))]
    pub fn scale(&mut self, rhs: f64) {
        let _ = rhs;
        match self.absent {}
    }

    /// `SwiftUI.EmptyAnimatableData.magnitudeSquared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnitudeSquared"))]
    pub fn magnitude_squared(&self) -> f64 {
        match self.absent {}
    }
}
