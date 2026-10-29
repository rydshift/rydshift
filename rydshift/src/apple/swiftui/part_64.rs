// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl MagnifyGestureValue {
    /// `SwiftUI.MagnifyGesture.Value.time`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "time"))]
    pub fn time(&self) -> Date {
        match self.absent {}
    }

    /// Sets `SwiftUI.MagnifyGesture.Value.time`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "time", set))]
    pub fn set_time(&mut self, value: &Date) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.MagnifyGesture.Value.magnification`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnification"))]
    pub fn magnification(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.MagnifyGesture.Value.magnification`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnification", set))]
    pub fn set_magnification(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.MagnifyGesture.Value.velocity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "velocity"))]
    pub fn velocity(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.MagnifyGesture.Value.velocity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "velocity", set))]
    pub fn set_velocity(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.MagnifyGesture.Value.startAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startAnchor"))]
    pub fn start_anchor(&self) -> UnitPoint {
        match self.absent {}
    }

    /// Sets `SwiftUI.MagnifyGesture.Value.startAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startAnchor", set))]
    pub fn set_start_anchor(&mut self, value: &UnitPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.MagnifyGesture.Value.startLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startLocation"))]
    pub fn start_location(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `SwiftUI.MagnifyGesture.Value.startLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startLocation", set))]
    pub fn set_start_location(&mut self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUICore.MatchedGeometryProperties`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.MatchedGeometryProperties")
)]
pub struct MatchedGeometryProperties {
    pub(crate) absent: Absent,
}

impl Clone for MatchedGeometryProperties {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl MatchedGeometryProperties {
    /// `SwiftUICore.MatchedGeometryProperties.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> u32 {
        match self.absent {}
    }

    /// `SwiftUICore.MatchedGeometryProperties.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: u32) -> MatchedGeometryProperties {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUICore.MatchedGeometryProperties.position`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "position"))]
    pub fn position(platform: Platform) -> MatchedGeometryProperties {
        platform.never()
    }

    /// `SwiftUICore.MatchedGeometryProperties.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "size"))]
    pub fn size(platform: Platform) -> MatchedGeometryProperties {
        platform.never()
    }

    /// `SwiftUICore.MatchedGeometryProperties.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "frame"))]
    pub fn frame(platform: Platform) -> MatchedGeometryProperties {
        platform.never()
    }
}

/// `SwiftUICore.Material`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Material"))]
pub struct Material {
    pub(crate) absent: Absent,
}

impl Clone for Material {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Material {
    /// `SwiftUICore.Material.regular`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "regular"))]
    pub fn regular(platform: Platform) -> Material {
        platform.never()
    }

    /// `SwiftUICore.Material.thick`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "thick"))]
    pub fn thick(platform: Platform) -> Material {
        platform.never()
    }

    /// `SwiftUICore.Material.thin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "thin"))]
    pub fn thin(platform: Platform) -> Material {
        platform.never()
    }

    /// `SwiftUICore.Material.ultraThin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ultraThin"))]
    pub fn ultra_thin(platform: Platform) -> Material {
        platform.never()
    }

    /// `SwiftUICore.Material.ultraThick`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ultraThick"))]
    pub fn ultra_thick(platform: Platform) -> Material {
        platform.never()
    }

    /// `SwiftUICore.Material.bar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bar"))]
    pub fn bar(platform: Platform) -> Material {
        platform.never()
    }

    /// `SwiftUICore.Material.materialActiveAppearance(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "materialActiveAppearance(_:)")
    )]
    pub fn material_active_appearance(&self, appearance: &MaterialActiveAppearance) -> Material {
        let _ = appearance;
        match self.absent {}
    }
}

/// `SwiftUICore.MaterialActiveAppearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.MaterialActiveAppearance")
)]
pub struct MaterialActiveAppearance {
    pub(crate) absent: Absent,
}

impl Clone for MaterialActiveAppearance {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
