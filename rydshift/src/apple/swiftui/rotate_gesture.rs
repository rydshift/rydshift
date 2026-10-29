// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.RotateGesture`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.RotateGesture"))]
pub struct RotateGesture {
    pub(crate) absent: Absent,
}

impl Clone for RotateGesture {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl RotateGesture {
    /// `SwiftUI.RotateGesture.minimumAngleDelta`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumAngleDelta"))]
    pub fn minimum_angle_delta(&self) -> Angle {
        match self.absent {}
    }

    /// Sets `SwiftUI.RotateGesture.minimumAngleDelta`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumAngleDelta", set))]
    pub fn set_minimum_angle_delta(&mut self, value: &Angle) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.RotateGesture.init(minimumAngleDelta:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(minimumAngleDelta:)"))]
    pub fn with_minimum_angle_delta(
        platform: Platform,
        minimum_angle_delta: &Angle,
    ) -> RotateGesture {
        let _ = minimum_angle_delta;
        platform.never()
    }
}

/// `SwiftUI.RotateGesture.Value`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.RotateGesture.Value")
)]
pub struct RotateGestureValue {
    pub(crate) absent: Absent,
}

impl Clone for RotateGestureValue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl RotateGestureValue {
    /// `SwiftUI.RotateGesture.Value.time`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "time"))]
    pub fn time(&self) -> Date {
        match self.absent {}
    }

    /// Sets `SwiftUI.RotateGesture.Value.time`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "time", set))]
    pub fn set_time(&mut self, value: &Date) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.RotateGesture.Value.rotation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rotation"))]
    pub fn rotation(&self) -> Angle {
        match self.absent {}
    }

    /// Sets `SwiftUI.RotateGesture.Value.rotation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rotation", set))]
    pub fn set_rotation(&mut self, value: &Angle) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.RotateGesture.Value.velocity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "velocity"))]
    pub fn velocity(&self) -> Angle {
        match self.absent {}
    }

    /// Sets `SwiftUI.RotateGesture.Value.velocity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "velocity", set))]
    pub fn set_velocity(&mut self, value: &Angle) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.RotateGesture.Value.startAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startAnchor"))]
    pub fn start_anchor(&self) -> UnitPoint {
        match self.absent {}
    }

    /// Sets `SwiftUI.RotateGesture.Value.startAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startAnchor", set))]
    pub fn set_start_anchor(&mut self, value: &UnitPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.RotateGesture.Value.startLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startLocation"))]
    pub fn start_location(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `SwiftUI.RotateGesture.Value.startLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startLocation", set))]
    pub fn set_start_location(&mut self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.RoundedBorderTextFieldStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.RoundedBorderTextFieldStyle")
)]
pub struct RoundedBorderTextFieldStyle {
    pub(crate) absent: Absent,
}

impl Clone for RoundedBorderTextFieldStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl RoundedBorderTextFieldStyle {
    /// `SwiftUI.RoundedBorderTextFieldStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> RoundedBorderTextFieldStyle {
        platform.never()
    }
}

/// `SwiftUI.RoundedCornerStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.RoundedCornerStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RoundedCornerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "circular"))]
    Circular,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "continuous"))]
    Continuous,
}

/// `SwiftUI.RoundedRectangle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.RoundedRectangle"))]
pub struct RoundedRectangle {
    pub(crate) absent: Absent,
}

impl Clone for RoundedRectangle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.RoundedRectangle` to `SwiftUI.View`.
impl View for RoundedRectangle {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}
