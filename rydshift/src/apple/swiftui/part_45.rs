// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Gradient {
    /// `SwiftUICore.Gradient.stops`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stops"))]
    pub fn stops(&self) -> Vec<GradientStop> {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Gradient.stops`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stops", set))]
    pub fn set_stops(&mut self, value: &[&GradientStop]) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Gradient.init(stops:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stops:)"))]
    pub fn with_stops(platform: Platform, stops: &[&GradientStop]) -> Gradient {
        let _ = stops;
        platform.never()
    }

    /// `SwiftUICore.Gradient.init(colors:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(colors:)"))]
    pub fn with_colors(platform: Platform, colors: &[&Color]) -> Gradient {
        let _ = colors;
        platform.never()
    }

    /// `SwiftUICore.Gradient.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.Gradient.colorSpace(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "colorSpace(_:)"))]
    pub fn color_space(&self, space: &GradientColorSpace) -> AnyGradient {
        let _ = space;
        match self.absent {}
    }
}

/// `SwiftUICore.Gradient.ColorSpace`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.Gradient.ColorSpace")
)]
pub struct GradientColorSpace {
    pub(crate) absent: Absent,
}

impl Clone for GradientColorSpace {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GradientColorSpace {
    /// `SwiftUICore.Gradient.ColorSpace.device`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "device"))]
    pub fn device(platform: Platform) -> GradientColorSpace {
        platform.never()
    }

    /// `SwiftUICore.Gradient.ColorSpace.perceptual`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "perceptual"))]
    pub fn perceptual(platform: Platform) -> GradientColorSpace {
        platform.never()
    }

    /// `SwiftUICore.Gradient.ColorSpace.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUICore.Gradient.Stop`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.Gradient.Stop")
)]
pub struct GradientStop {
    pub(crate) absent: Absent,
}

impl Clone for GradientStop {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GradientStop {
    /// `SwiftUICore.Gradient.Stop.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color"))]
    pub fn color(&self) -> Color {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Gradient.Stop.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color", set))]
    pub fn set_color(&mut self, value: &Color) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Gradient.Stop.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location"))]
    pub fn location(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Gradient.Stop.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location", set))]
    pub fn set_location(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Gradient.Stop.init(color:location:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(color:location:)"))]
    pub fn with_color_location(platform: Platform, color: &Color, location: f64) -> GradientStop {
        let _ = (color, location);
        platform.never()
    }

    /// `SwiftUICore.Gradient.Stop.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.GraphicalDatePickerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GraphicalDatePickerStyle")
)]
pub struct GraphicalDatePickerStyle {
    pub(crate) absent: Absent,
}

impl Clone for GraphicalDatePickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GraphicalDatePickerStyle {
    /// `SwiftUI.GraphicalDatePickerStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> GraphicalDatePickerStyle {
        platform.never()
    }
}

/// `SwiftUICore.GraphicsContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.GraphicsContext")
)]
pub struct GraphicsContext {
    pub(crate) absent: Absent,
}

impl Clone for GraphicsContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
