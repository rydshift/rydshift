// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Color {
    /// `SwiftUICore.Color.black`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "black"))]
    pub fn black(platform: Platform) -> Color {
        platform.never()
    }

    /// `SwiftUICore.Color.clear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "clear"))]
    pub fn clear(platform: Platform) -> Color {
        platform.never()
    }

    /// `SwiftUICore.Color.primary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "primary"))]
    pub fn primary(platform: Platform) -> Color {
        platform.never()
    }

    /// `SwiftUICore.Color.secondary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "secondary"))]
    pub fn secondary(platform: Platform) -> Color {
        platform.never()
    }

    /// `SwiftUICore.Color.headroom(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "headroom(_:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn headroom(&self, since: Since26_0, headroom: Option<f64>) -> Color {
        let _ = (since, headroom);
        match self.absent {}
    }

    /// `SwiftUICore.Color.exposureAdjust(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "exposureAdjust(_:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn exposure_adjust(&self, since: Since26_0, stops: f64) -> Color {
        let _ = (since, stops);
        match self.absent {}
    }

    /// `SwiftUICore.Color.resolve(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resolve(in:)"))]
    pub fn resolve(&self, environment: &EnvironmentValues) -> ColorResolved {
        let _ = environment;
        match self.absent {}
    }

    /// `SwiftUICore.Color.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `SwiftUICore.Color.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.Color.init(cgColor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgColor:)"))]
    pub fn with_cg_color(platform: Platform, cg_color: &CgColor) -> Color {
        let _ = cg_color;
        platform.never()
    }
}

impl Color {
    /// `SwiftUICore.Color.init(_:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:bundle:)"))]
    pub fn with_bundle(platform: Platform, name: &str, bundle: Option<&Bundle>) -> Color {
        let _ = (name, bundle);
        platform.never()
    }

    /// `SwiftUICore.Color.opacity(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "opacity(_:)"))]
    pub fn opacity(&self, opacity: f64) -> Color {
        let _ = opacity;
        match self.absent {}
    }

    /// `SwiftUICore.Color.mix(with:by:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mix(with:by:in:)"))]
    pub fn mix(&self, rhs: &Color, fraction: f64, color_space: &GradientColorSpace) -> Color {
        let _ = (rhs, fraction, color_space);
        match self.absent {}
    }
}

/// `SwiftUICore.ColorMatrix`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.ColorMatrix"))]
pub struct ColorMatrix {
    pub(crate) absent: Absent,
}

impl Clone for ColorMatrix {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ColorMatrix {
    /// `SwiftUICore.ColorMatrix.r1`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "r1"))]
    pub fn r1(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ColorMatrix.r1`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "r1", set))]
    pub fn set_r1(&mut self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ColorMatrix.r2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "r2"))]
    pub fn r2(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ColorMatrix.r2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "r2", set))]
    pub fn set_r2(&mut self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ColorMatrix.r3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "r3"))]
    pub fn r3(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ColorMatrix.r3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "r3", set))]
    pub fn set_r3(&mut self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ColorMatrix.r4`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "r4"))]
    pub fn r4(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ColorMatrix.r4`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "r4", set))]
    pub fn set_r4(&mut self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ColorMatrix.r5`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "r5"))]
    pub fn r5(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ColorMatrix.r5`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "r5", set))]
    pub fn set_r5(&mut self, value: f32) {
        let _ = value;
        match self.absent {}
    }
}
