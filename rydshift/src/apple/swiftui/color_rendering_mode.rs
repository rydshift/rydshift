// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUICore.ColorRenderingMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "SwiftUICore.ColorRenderingMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ColorRenderingMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "nonLinear"))]
    NonLinear,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "linear"))]
    Linear,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "extendedLinear"))]
    ExtendedLinear,
}

/// `SwiftUICore.Color.Resolved`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.Color.Resolved")
)]
pub struct ColorResolved {
    pub(crate) absent: Absent,
}

impl Clone for ColorResolved {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ColorResolved {
    /// `SwiftUICore.Color.Resolved.linearRed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "linearRed"))]
    pub fn linear_red(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Color.Resolved.linearRed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "linearRed", set))]
    pub fn set_linear_red(&mut self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Color.Resolved.linearGreen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "linearGreen"))]
    pub fn linear_green(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Color.Resolved.linearGreen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "linearGreen", set))]
    pub fn set_linear_green(&mut self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Color.Resolved.linearBlue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "linearBlue"))]
    pub fn linear_blue(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Color.Resolved.linearBlue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "linearBlue", set))]
    pub fn set_linear_blue(&mut self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Color.Resolved.opacity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "opacity"))]
    pub fn opacity(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Color.Resolved.opacity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "opacity", set))]
    pub fn set_opacity(&mut self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Color.Resolved.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.Color.Resolved.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }
}

impl ColorResolved {
    /// `SwiftUICore.Color.Resolved.init(colorSpace:red:green:blue:opacity:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(colorSpace:red:green:blue:opacity:)")
    )]
    pub fn with_color_space_red_green_blue_opacity(
        platform: Platform,
        color_space: ColorRgbColorSpace,
        red: f32,
        green: f32,
        blue: f32,
        opacity: f32,
    ) -> ColorResolved {
        let _ = (color_space, red, green, blue, opacity);
        platform.never()
    }

    /// `SwiftUICore.Color.Resolved.red`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "red"))]
    pub fn red(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Color.Resolved.red`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "red", set))]
    pub fn set_red(&mut self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Color.Resolved.green`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "green"))]
    pub fn green(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Color.Resolved.green`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "green", set))]
    pub fn set_green(&mut self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Color.Resolved.blue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "blue"))]
    pub fn blue(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Color.Resolved.blue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "blue", set))]
    pub fn set_blue(&mut self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Color.Resolved.cgColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cgColor"))]
    pub fn cg_color(&self) -> CgColor {
        match self.absent {}
    }
}

/// `SwiftUICore.Color.RGBColorSpace`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "SwiftUICore.Color.RGBColorSpace")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ColorRgbColorSpace {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sRGB"))]
    SRgb,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sRGBLinear"))]
    SRgbLinear,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "displayP3"))]
    DisplayP3,
}

/// `SwiftUICore.ColorScheme`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.ColorScheme"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ColorScheme {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "light"))]
    Light,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "dark"))]
    Dark,
}

/// `SwiftUICore.ColorSchemeContrast`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "SwiftUICore.ColorSchemeContrast")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ColorSchemeContrast {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "standard"))]
    Standard,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "increased"))]
    Increased,
}

/// `SwiftUI.ColumnsFormStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ColumnsFormStyle"))]
pub struct ColumnsFormStyle {
    pub(crate) absent: Absent,
}

impl Clone for ColumnsFormStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ColumnsFormStyle {
    /// `SwiftUI.ColumnsFormStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> ColumnsFormStyle {
        platform.never()
    }
}
