// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Animation {
    /// `SwiftUI.Animation.spring(duration:bounce:blendDuration:)`.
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

    /// `SwiftUI.Animation.spring(response:dampingFraction:blendDuration:)`.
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

    /// `SwiftUI.Animation.spring`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "spring"))]
    pub fn spring(platform: Platform) -> Animation {
        platform.never()
    }

    /// `SwiftUI.Animation.interactiveSpring(response:dampingFraction:blendDuration:)`.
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

    /// `SwiftUI.Animation.interactiveSpring`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "interactiveSpring"))]
    pub fn interactive_spring(platform: Platform) -> Animation {
        platform.never()
    }

    /// `SwiftUI.Animation.interactiveSpring(duration:extraBounce:blendDuration:)`.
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

    /// `SwiftUI.Animation.smooth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "smooth"))]
    pub fn smooth(platform: Platform) -> Animation {
        platform.never()
    }

    /// `SwiftUI.Animation.smooth(duration:extraBounce:)`.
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

    /// `SwiftUI.Animation.snappy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "snappy"))]
    pub fn snappy(platform: Platform) -> Animation {
        platform.never()
    }

    /// `SwiftUI.Animation.snappy(duration:extraBounce:)`.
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

impl Animation {
    /// `SwiftUI.Animation.bouncy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bouncy"))]
    pub fn bouncy(platform: Platform) -> Animation {
        platform.never()
    }

    /// `SwiftUI.Animation.bouncy(duration:extraBounce:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "bouncy(duration:extraBounce:)")
    )]
    pub fn bouncy_duration_extra_bounce(
        platform: Platform,
        duration: f64,
        extra_bounce: f64,
    ) -> Animation {
        let _ = (duration, extra_bounce);
        platform.never()
    }

    /// `SwiftUI.Animation.easeInOut(duration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "easeInOut(duration:)"))]
    pub fn ease_in_out_duration(platform: Platform, duration: f64) -> Animation {
        let _ = duration;
        platform.never()
    }

    /// `SwiftUI.Animation.easeInOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "easeInOut"))]
    pub fn ease_in_out(platform: Platform) -> Animation {
        platform.never()
    }

    /// `SwiftUI.Animation.easeIn(duration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "easeIn(duration:)"))]
    pub fn ease_in_duration(platform: Platform, duration: f64) -> Animation {
        let _ = duration;
        platform.never()
    }

    /// `SwiftUI.Animation.easeIn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "easeIn"))]
    pub fn ease_in(platform: Platform) -> Animation {
        platform.never()
    }

    /// `SwiftUI.Animation.easeOut(duration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "easeOut(duration:)"))]
    pub fn ease_out_duration(platform: Platform, duration: f64) -> Animation {
        let _ = duration;
        platform.never()
    }

    /// `SwiftUI.Animation.easeOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "easeOut"))]
    pub fn ease_out(platform: Platform) -> Animation {
        platform.never()
    }

    /// `SwiftUI.Animation.linear(duration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "linear(duration:)"))]
    pub fn linear_duration(platform: Platform, duration: f64) -> Animation {
        let _ = duration;
        platform.never()
    }

    /// `SwiftUI.Animation.linear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "linear"))]
    pub fn linear(platform: Platform) -> Animation {
        platform.never()
    }
}

impl Animation {
    /// `SwiftUI.Animation.timingCurve(_:_:_:_:duration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "timingCurve(_:_:_:_:duration:)")
    )]
    pub fn timing_curve_duration_f64_f64_f64_f64(
        platform: Platform,
        p_1_x: f64,
        p_1_y: f64,
        p_2_x: f64,
        p_2_y: f64,
        duration: f64,
    ) -> Animation {
        let _ = (p_1_x, p_1_y, p_2_x, p_2_y, duration);
        platform.never()
    }

    /// `SwiftUI.Animation.repeatCount(_:autoreverses:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "repeatCount(_:autoreverses:)")
    )]
    pub fn repeat_count(&self, repeat_count: isize, autoreverses: bool) -> Animation {
        let _ = (repeat_count, autoreverses);
        match self.absent {}
    }

    /// `SwiftUI.Animation.repeatForever(autoreverses:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "repeatForever(autoreverses:)")
    )]
    pub fn repeat_forever(&self, autoreverses: bool) -> Animation {
        let _ = autoreverses;
        match self.absent {}
    }

    /// `SwiftUI.Animation.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.Animation.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `SwiftUI.Animation.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}
