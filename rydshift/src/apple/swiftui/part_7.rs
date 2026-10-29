// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Animation {
    /// `SwiftUICore.Animation.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> Animation {
        platform.never()
    }

    /// `SwiftUICore.Animation.speed(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "speed(_:)"))]
    pub fn speed(&self, speed: f64) -> Animation {
        let _ = speed;
        match self.absent {}
    }

    /// `SwiftUICore.Animation.timingCurve(_:duration:)`.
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

    /// `SwiftUICore.Animation.spring(_:blendDuration:)`.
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

    /// `SwiftUICore.Animation.interpolatingSpring(_:initialVelocity:)`.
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

    /// `SwiftUICore.Animation.logicallyComplete(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "logicallyComplete(after:)"))]
    pub fn logically_complete(&self, duration: f64) -> Animation {
        let _ = duration;
        match self.absent {}
    }

    /// `SwiftUICore.Animation.interpolatingSpring(mass:stiffness:damping:initialVelocity:)`.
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

    /// `SwiftUICore.Animation.interpolatingSpring(duration:bounce:initialVelocity:)`.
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

    /// `SwiftUICore.Animation.interpolatingSpring`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "interpolatingSpring")
    )]
    pub fn interpolating_spring(platform: Platform) -> Animation {
        platform.never()
    }

    /// `SwiftUICore.Animation.delay(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "delay(_:)"))]
    pub fn delay(&self, delay: f64) -> Animation {
        let _ = delay;
        match self.absent {}
    }
}

impl Animation {
    /// `SwiftUICore.Animation.spring(duration:bounce:blendDuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "spring(duration:bounce:blendDuration:)")
    )]
    pub fn spring_duration_bounce_blend_duration(
        platform: Platform,
        duration: f64,
        bounce: f64,
        blend_duration: f64,
    ) -> Animation {
        let _ = (duration, bounce, blend_duration);
        platform.never()
    }

    /// `SwiftUICore.Animation.spring(response:dampingFraction:blendDuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "spring(response:dampingFraction:blendDuration:)")
    )]
    pub fn spring_response_damping_fraction_blend_duration(
        platform: Platform,
        response: f64,
        damping_fraction: f64,
        blend_duration: f64,
    ) -> Animation {
        let _ = (response, damping_fraction, blend_duration);
        platform.never()
    }

    /// `SwiftUICore.Animation.spring`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "spring"))]
    pub fn spring(platform: Platform) -> Animation {
        platform.never()
    }

    /// `SwiftUICore.Animation.interactiveSpring(response:dampingFraction:blendDuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "interactiveSpring(response:dampingFraction:blendDuration:)"
        )
    )]
    pub fn interactive_spring_response_damping_fraction_blend_duration(
        platform: Platform,
        response: f64,
        damping_fraction: f64,
        blend_duration: f64,
    ) -> Animation {
        let _ = (response, damping_fraction, blend_duration);
        platform.never()
    }

    /// `SwiftUICore.Animation.interactiveSpring`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "interactiveSpring"))]
    pub fn interactive_spring(platform: Platform) -> Animation {
        platform.never()
    }

    /// `SwiftUICore.Animation.interactiveSpring(duration:extraBounce:blendDuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "interactiveSpring(duration:extraBounce:blendDuration:)"
        )
    )]
    pub fn interactive_spring_duration_extra_bounce_blend_duration(
        platform: Platform,
        duration: f64,
        extra_bounce: f64,
        blend_duration: f64,
    ) -> Animation {
        let _ = (duration, extra_bounce, blend_duration);
        platform.never()
    }

    /// `SwiftUICore.Animation.smooth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "smooth"))]
    pub fn smooth(platform: Platform) -> Animation {
        platform.never()
    }

    /// `SwiftUICore.Animation.smooth(duration:extraBounce:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "smooth(duration:extraBounce:)")
    )]
    pub fn smooth_duration_extra_bounce(
        platform: Platform,
        duration: f64,
        extra_bounce: f64,
    ) -> Animation {
        let _ = (duration, extra_bounce);
        platform.never()
    }

    /// `SwiftUICore.Animation.snappy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "snappy"))]
    pub fn snappy(platform: Platform) -> Animation {
        platform.never()
    }

    /// `SwiftUICore.Animation.snappy(duration:extraBounce:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "snappy(duration:extraBounce:)")
    )]
    pub fn snappy_duration_extra_bounce(
        platform: Platform,
        duration: f64,
        extra_bounce: f64,
    ) -> Animation {
        let _ = (duration, extra_bounce);
        platform.never()
    }
}
