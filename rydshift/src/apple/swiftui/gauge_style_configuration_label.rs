// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.GaugeStyleConfiguration.Label`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GaugeStyleConfiguration.Label")
)]
pub struct GaugeStyleConfigurationLabel {
    pub(crate) absent: Absent,
}

impl Clone for GaugeStyleConfigurationLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.GaugeStyleConfiguration.MarkedValueLabel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GaugeStyleConfiguration.MarkedValueLabel")
)]
pub struct GaugeStyleConfigurationMarkedValueLabel {
    pub(crate) absent: Absent,
}

impl Clone for GaugeStyleConfigurationMarkedValueLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.GaugeStyleConfiguration.MaximumValueLabel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GaugeStyleConfiguration.MaximumValueLabel")
)]
pub struct GaugeStyleConfigurationMaximumValueLabel {
    pub(crate) absent: Absent,
}

impl Clone for GaugeStyleConfigurationMaximumValueLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.GaugeStyleConfiguration.MinimumValueLabel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GaugeStyleConfiguration.MinimumValueLabel")
)]
pub struct GaugeStyleConfigurationMinimumValueLabel {
    pub(crate) absent: Absent,
}

impl Clone for GaugeStyleConfigurationMinimumValueLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUICore.GeometryProxy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.GeometryProxy")
)]
pub struct GeometryProxy {
    pub(crate) absent: Absent,
}

impl Clone for GeometryProxy {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GeometryProxy {
    /// `SwiftUICore.GeometryProxy.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size"))]
    pub fn size(&self) -> CgSize {
        match self.absent {}
    }

    /// `SwiftUICore.GeometryProxy.safeAreaInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "safeAreaInsets"))]
    pub fn safe_area_insets(&self) -> EdgeInsets {
        match self.absent {}
    }

    /// `SwiftUICore.GeometryProxy.bounds(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "bounds(of:)"))]
    pub fn bounds(&self, coordinate_space: &NamedCoordinateSpace) -> Option<CgRect> {
        let _ = coordinate_space;
        match self.absent {}
    }
}

/// `SwiftUICore.GestureMask`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.GestureMask"))]
pub struct GestureMask {
    pub(crate) absent: Absent,
}

impl Clone for GestureMask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GestureMask {
    /// `SwiftUICore.GestureMask.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> u32 {
        match self.absent {}
    }

    /// `SwiftUICore.GestureMask.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: u32) -> GestureMask {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUICore.GestureMask.none`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "none"))]
    pub fn none(platform: Platform) -> GestureMask {
        platform.never()
    }

    /// `SwiftUICore.GestureMask.gesture`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gesture"))]
    pub fn gesture(platform: Platform) -> GestureMask {
        platform.never()
    }

    /// `SwiftUICore.GestureMask.subviews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "subviews"))]
    pub fn subviews(platform: Platform) -> GestureMask {
        platform.never()
    }

    /// `SwiftUICore.GestureMask.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> GestureMask {
        platform.never()
    }
}

/// `SwiftUICore.GlobalCoordinateSpace`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.GlobalCoordinateSpace")
)]
pub struct GlobalCoordinateSpace {
    pub(crate) absent: Absent,
}

impl Clone for GlobalCoordinateSpace {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GlobalCoordinateSpace {
    /// `SwiftUICore.GlobalCoordinateSpace.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> GlobalCoordinateSpace {
        platform.never()
    }
}

/// `SwiftUICore.Gradient`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Gradient"))]
pub struct Gradient {
    pub(crate) absent: Absent,
}

impl Clone for Gradient {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
