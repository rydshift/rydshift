// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Angle {
    /// `SwiftUICore.Angle.magnitude`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnitude"))]
    pub fn magnitude(&self) -> f64 {
        match self.absent {}
    }

    /// `SwiftUICore.Angle.negate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "negate()"))]
    pub fn negate(&mut self) {
        match self.absent {}
    }

    /// `SwiftUICore.Angle.radians`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "radians"))]
    pub fn radians(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Angle.radians`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "radians", set))]
    pub fn set_radians(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Angle.degrees`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "degrees"))]
    pub fn degrees(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Angle.degrees`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "degrees", set))]
    pub fn set_degrees(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Angle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Angle {
        platform.never()
    }

    /// `SwiftUICore.Angle.init(radians:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(radians:)"))]
    pub fn with_radians(platform: Platform, radians: f64) -> Angle {
        let _ = radians;
        platform.never()
    }

    /// `SwiftUICore.Angle.init(degrees:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(degrees:)"))]
    pub fn with_degrees(platform: Platform, degrees: f64) -> Angle {
        let _ = degrees;
        platform.never()
    }

    /// `SwiftUICore.Angle.radians(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "radians(_:)"))]
    pub fn radians_f64(platform: Platform, radians: f64) -> Angle {
        let _ = radians;
        platform.never()
    }
}

impl Angle {
    /// `SwiftUICore.Angle.degrees(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "degrees(_:)"))]
    pub fn degrees_f64(platform: Platform, degrees: f64) -> Angle {
        let _ = degrees;
        platform.never()
    }

    /// `SwiftUICore.Angle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.Angle.animatableData`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animatableData"))]
    pub fn animatable_data(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Angle.animatableData`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animatableData", set))]
    pub fn set_animatable_data(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Angle.zero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zero"))]
    pub fn zero(platform: Platform) -> Angle {
        platform.never()
    }
}

/// `SwiftUICore.AngularGradient`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.AngularGradient")
)]
pub struct AngularGradient {
    pub(crate) absent: Absent,
}

impl Clone for AngularGradient {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AngularGradient {
    /// `SwiftUICore.AngularGradient.init(gradient:center:startAngle:endAngle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(gradient:center:startAngle:endAngle:)")
    )]
    pub fn with_gradient_center_start_angle_end_angle(
        platform: Platform,
        gradient: &Gradient,
        center: &UnitPoint,
        start_angle: &Angle,
        end_angle: &Angle,
    ) -> AngularGradient {
        let _ = (gradient, center, start_angle, end_angle);
        platform.never()
    }

    /// `SwiftUICore.AngularGradient.init(colors:center:startAngle:endAngle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(colors:center:startAngle:endAngle:)")
    )]
    pub fn with_colors_center_start_angle_end_angle(
        platform: Platform,
        colors: &[&Color],
        center: &UnitPoint,
        start_angle: &Angle,
        end_angle: &Angle,
    ) -> AngularGradient {
        let _ = (colors, center, start_angle, end_angle);
        platform.never()
    }

    /// `SwiftUICore.AngularGradient.init(stops:center:startAngle:endAngle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(stops:center:startAngle:endAngle:)")
    )]
    pub fn with_stops_center_start_angle_end_angle(
        platform: Platform,
        stops: &[&GradientStop],
        center: &UnitPoint,
        start_angle: &Angle,
        end_angle: &Angle,
    ) -> AngularGradient {
        let _ = (stops, center, start_angle, end_angle);
        platform.never()
    }

    /// `SwiftUICore.AngularGradient.init(gradient:center:angle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(gradient:center:angle:)"))]
    pub fn with_gradient_center_angle(
        platform: Platform,
        gradient: &Gradient,
        center: &UnitPoint,
        angle: &Angle,
    ) -> AngularGradient {
        let _ = (gradient, center, angle);
        platform.never()
    }

    /// `SwiftUICore.AngularGradient.init(colors:center:angle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(colors:center:angle:)"))]
    pub fn with_colors_center_angle(
        platform: Platform,
        colors: &[&Color],
        center: &UnitPoint,
        angle: &Angle,
    ) -> AngularGradient {
        let _ = (colors, center, angle);
        platform.never()
    }

    /// `SwiftUICore.AngularGradient.init(stops:center:angle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stops:center:angle:)"))]
    pub fn with_stops_center_angle(
        platform: Platform,
        stops: &[&GradientStop],
        center: &UnitPoint,
        angle: &Angle,
    ) -> AngularGradient {
        let _ = (stops, center, angle);
        platform.never()
    }
}

/// `SwiftUICore.Animation`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Animation"))]
pub struct Animation {
    pub(crate) absent: Absent,
}

impl Clone for Animation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
