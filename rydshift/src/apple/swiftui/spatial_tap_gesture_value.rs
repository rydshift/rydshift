// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.SpatialTapGesture.Value`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SpatialTapGesture.Value")
)]
pub struct SpatialTapGestureValue {
    pub(crate) absent: Absent,
}

impl Clone for SpatialTapGestureValue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SpatialTapGestureValue {
    /// `SwiftUI.SpatialTapGesture.Value.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location"))]
    pub fn location(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `SwiftUI.SpatialTapGesture.Value.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location", set))]
    pub fn set_location(&mut self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUICore.Spring`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Spring"))]
pub struct Spring {
    pub(crate) absent: Absent,
}

impl Clone for Spring {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Spring {
    /// `SwiftUICore.Spring.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.Spring.init(duration:bounce:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(duration:bounce:)"))]
    pub fn with_duration_bounce(platform: Platform, duration: f64, bounce: f64) -> Spring {
        let _ = (duration, bounce);
        platform.never()
    }

    /// `SwiftUICore.Spring.duration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }

    /// `SwiftUICore.Spring.bounce`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounce"))]
    pub fn bounce(&self) -> f64 {
        match self.absent {}
    }

    /// `SwiftUICore.Spring.init(response:dampingRatio:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(response:dampingRatio:)"))]
    pub fn with_response_damping_ratio(
        platform: Platform,
        response: f64,
        damping_ratio: f64,
    ) -> Spring {
        let _ = (response, damping_ratio);
        platform.never()
    }

    /// `SwiftUICore.Spring.response`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "response"))]
    pub fn response(&self) -> f64 {
        match self.absent {}
    }

    /// `SwiftUICore.Spring.dampingRatio`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dampingRatio"))]
    pub fn damping_ratio(&self) -> f64 {
        match self.absent {}
    }

    /// `SwiftUICore.Spring.init(mass:stiffness:damping:allowOverDamping:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(mass:stiffness:damping:allowOverDamping:)")
    )]
    pub fn with_mass_stiffness_damping_allow_over_damping(
        platform: Platform,
        mass: f64,
        stiffness: f64,
        damping: f64,
        allow_over_damping: bool,
    ) -> Spring {
        let _ = (mass, stiffness, damping, allow_over_damping);
        platform.never()
    }

    /// `SwiftUICore.Spring.mass`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mass"))]
    pub fn mass(&self) -> f64 {
        match self.absent {}
    }

    /// `SwiftUICore.Spring.stiffness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stiffness"))]
    pub fn stiffness(&self) -> f64 {
        match self.absent {}
    }
}

impl Spring {
    /// `SwiftUICore.Spring.damping`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "damping"))]
    pub fn damping(&self) -> f64 {
        match self.absent {}
    }

    /// `SwiftUICore.Spring.init(settlingDuration:dampingRatio:epsilon:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(settlingDuration:dampingRatio:epsilon:)")
    )]
    pub fn with_settling_duration_damping_ratio_epsilon(
        platform: Platform,
        settling_duration: f64,
        damping_ratio: f64,
        epsilon: f64,
    ) -> Spring {
        let _ = (settling_duration, damping_ratio, epsilon);
        platform.never()
    }

    /// `SwiftUICore.Spring.settlingDuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "settlingDuration"))]
    pub fn settling_duration(&self) -> f64 {
        match self.absent {}
    }

    /// `SwiftUICore.Spring.smooth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "smooth"))]
    pub fn smooth(platform: Platform) -> Spring {
        platform.never()
    }

    /// `SwiftUICore.Spring.smooth(duration:extraBounce:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "smooth(duration:extraBounce:)")
    )]
    pub fn smooth_duration_extra_bounce(
        platform: Platform,
        duration: f64,
        extra_bounce: f64,
    ) -> Spring {
        let _ = (duration, extra_bounce);
        platform.never()
    }

    /// `SwiftUICore.Spring.snappy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "snappy"))]
    pub fn snappy(platform: Platform) -> Spring {
        platform.never()
    }

    /// `SwiftUICore.Spring.snappy(duration:extraBounce:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "snappy(duration:extraBounce:)")
    )]
    pub fn snappy_duration_extra_bounce(
        platform: Platform,
        duration: f64,
        extra_bounce: f64,
    ) -> Spring {
        let _ = (duration, extra_bounce);
        platform.never()
    }

    /// `SwiftUICore.Spring.bouncy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bouncy"))]
    pub fn bouncy(platform: Platform) -> Spring {
        platform.never()
    }

    /// `SwiftUICore.Spring.bouncy(duration:extraBounce:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "bouncy(duration:extraBounce:)")
    )]
    pub fn bouncy_duration_extra_bounce(
        platform: Platform,
        duration: f64,
        extra_bounce: f64,
    ) -> Spring {
        let _ = (duration, extra_bounce);
        platform.never()
    }
}

/// `SwiftUI.SpringLoadingBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SpringLoadingBehavior")
)]
pub struct SpringLoadingBehavior {
    pub(crate) absent: Absent,
}

impl Clone for SpringLoadingBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
