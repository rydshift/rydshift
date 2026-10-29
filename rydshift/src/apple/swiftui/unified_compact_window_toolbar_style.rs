// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.UnifiedCompactWindowToolbarStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.UnifiedCompactWindowToolbarStyle",
        available = "macOS 15.0"
    )
)]
pub struct UnifiedCompactWindowToolbarStyle {
    pub(crate) absent: Absent,
}

impl Clone for UnifiedCompactWindowToolbarStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnifiedCompactWindowToolbarStyle {
    /// `SwiftUI.UnifiedCompactWindowToolbarStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> UnifiedCompactWindowToolbarStyle {
        platform.never()
    }

    /// `SwiftUI.UnifiedCompactWindowToolbarStyle.init(showsTitle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(showsTitle:)", available = "macOS 15.0")
    )]
    pub fn with_shows_title(
        platform: Platform,
        shows_title: bool,
    ) -> UnifiedCompactWindowToolbarStyle {
        let _ = shows_title;
        platform.never()
    }
}

/// `SwiftUI.UnifiedWindowToolbarStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.UnifiedWindowToolbarStyle",
        available = "macOS 15.0"
    )
)]
pub struct UnifiedWindowToolbarStyle {
    pub(crate) absent: Absent,
}

impl Clone for UnifiedWindowToolbarStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnifiedWindowToolbarStyle {
    /// `SwiftUI.UnifiedWindowToolbarStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> UnifiedWindowToolbarStyle {
        platform.never()
    }

    /// `SwiftUI.UnifiedWindowToolbarStyle.init(showsTitle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(showsTitle:)", available = "macOS 15.0")
    )]
    pub fn with_shows_title(platform: Platform, shows_title: bool) -> UnifiedWindowToolbarStyle {
        let _ = shows_title;
        platform.never()
    }
}

/// `SwiftUICore.UnitCurve`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.UnitCurve"))]
pub struct UnitCurve {
    pub(crate) absent: Absent,
}

impl Clone for UnitCurve {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitCurve {
    /// `SwiftUICore.UnitCurve.bezier(startControlPoint:endControlPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "bezier(startControlPoint:endControlPoint:)")
    )]
    pub fn bezier(
        platform: Platform,
        start_control_point: &UnitPoint,
        end_control_point: &UnitPoint,
    ) -> UnitCurve {
        let _ = (start_control_point, end_control_point);
        platform.never()
    }

    /// `SwiftUICore.UnitCurve.value(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "value(at:)"))]
    pub fn value(&self, progress: f64) -> f64 {
        let _ = progress;
        match self.absent {}
    }

    /// `SwiftUICore.UnitCurve.velocity(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "velocity(at:)"))]
    pub fn velocity(&self, progress: f64) -> f64 {
        let _ = progress;
        match self.absent {}
    }

    /// `SwiftUICore.UnitCurve.inverse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inverse"))]
    pub fn inverse(&self) -> UnitCurve {
        match self.absent {}
    }

    /// `SwiftUICore.UnitCurve.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.UnitCurve.easeInOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "easeInOut"))]
    pub fn ease_in_out(platform: Platform) -> UnitCurve {
        platform.never()
    }

    /// `SwiftUICore.UnitCurve.easeIn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "easeIn"))]
    pub fn ease_in(platform: Platform) -> UnitCurve {
        platform.never()
    }

    /// `SwiftUICore.UnitCurve.easeOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "easeOut"))]
    pub fn ease_out(platform: Platform) -> UnitCurve {
        platform.never()
    }

    /// `SwiftUICore.UnitCurve.circularEaseIn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "circularEaseIn"))]
    pub fn circular_ease_in(platform: Platform) -> UnitCurve {
        platform.never()
    }

    /// `SwiftUICore.UnitCurve.circularEaseOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "circularEaseOut"))]
    pub fn circular_ease_out(platform: Platform) -> UnitCurve {
        platform.never()
    }
}

impl UnitCurve {
    /// `SwiftUICore.UnitCurve.circularEaseInOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "circularEaseInOut"))]
    pub fn circular_ease_in_out(platform: Platform) -> UnitCurve {
        platform.never()
    }

    /// `SwiftUICore.UnitCurve.linear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "linear"))]
    pub fn linear(platform: Platform) -> UnitCurve {
        platform.never()
    }
}

/// `SwiftUICore.UnitPoint`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.UnitPoint"))]
pub struct UnitPoint {
    pub(crate) absent: Absent,
}

impl Clone for UnitPoint {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
