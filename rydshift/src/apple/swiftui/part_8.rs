// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AngularGradient {
    /// `SwiftUI.AngularGradient.init(gradient:center:startAngle:endAngle:)`.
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

    /// `SwiftUI.AngularGradient.init(colors:center:startAngle:endAngle:)`.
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

    /// `SwiftUI.AngularGradient.init(stops:center:startAngle:endAngle:)`.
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

    /// `SwiftUI.AngularGradient.init(gradient:center:angle:)`.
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

    /// `SwiftUI.AngularGradient.init(colors:center:angle:)`.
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

    /// `SwiftUI.AngularGradient.init(stops:center:angle:)`.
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

/// `SwiftUI.Animation`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Animation"))]
pub struct Animation {
    pub(crate) absent: Absent,
}

impl Clone for Animation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Animation {
    /// `SwiftUI.Animation.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> Animation {
        platform.never()
    }

    /// `SwiftUI.Animation.speed(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "speed(_:)"))]
    pub fn speed(&self, speed: f64) -> Animation {
        let _ = speed;
        match self.absent {}
    }

    /// `SwiftUI.Animation.timingCurve(_:duration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "timingCurve(_:duration:)")
    )]
    pub fn timing_curve_duration_unit_curve(
        platform: Platform,
        curve: &UnitCurve,
        duration: f64,
    ) -> Animation {
        let _ = (curve, duration);
        platform.never()
    }

    /// `SwiftUI.Animation.spring(_:blendDuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "spring(_:blendDuration:)")
    )]
    pub fn spring_blend_duration(
        platform: Platform,
        spring: &Spring,
        blend_duration: f64,
    ) -> Animation {
        let _ = (spring, blend_duration);
        platform.never()
    }

    /// `SwiftUI.Animation.interpolatingSpring(_:initialVelocity:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "interpolatingSpring(_:initialVelocity:)")
    )]
    pub fn interpolating_spring_initial_velocity(
        platform: Platform,
        spring: &Spring,
        initial_velocity: f64,
    ) -> Animation {
        let _ = (spring, initial_velocity);
        platform.never()
    }

    /// `SwiftUI.Animation.logicallyComplete(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "logicallyComplete(after:)"))]
    pub fn logically_complete(&self, duration: f64) -> Animation {
        let _ = duration;
        match self.absent {}
    }

    /// `SwiftUI.Animation.interpolatingSpring(mass:stiffness:damping:initialVelocity:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "interpolatingSpring(mass:stiffness:damping:initialVelocity:)"
        )
    )]
    pub fn interpolating_spring_mass_stiffness_damping_initial_velocity(
        platform: Platform,
        mass: f64,
        stiffness: f64,
        damping: f64,
        initial_velocity: f64,
    ) -> Animation {
        let _ = (mass, stiffness, damping, initial_velocity);
        platform.never()
    }

    /// `SwiftUI.Animation.interpolatingSpring(duration:bounce:initialVelocity:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "interpolatingSpring(duration:bounce:initialVelocity:)"
        )
    )]
    pub fn interpolating_spring_duration_bounce_initial_velocity(
        platform: Platform,
        duration: f64,
        bounce: f64,
        initial_velocity: f64,
    ) -> Animation {
        let _ = (duration, bounce, initial_velocity);
        platform.never()
    }

    /// `SwiftUI.Animation.interpolatingSpring`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "interpolatingSpring")
    )]
    pub fn interpolating_spring(platform: Platform) -> Animation {
        platform.never()
    }

    /// `SwiftUI.Animation.delay(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "delay(_:)"))]
    pub fn delay(&self, delay: f64) -> Animation {
        let _ = delay;
        match self.absent {}
    }
}
