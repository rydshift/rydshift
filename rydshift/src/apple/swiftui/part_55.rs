// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl GradientStop {
    /// `SwiftUI.Gradient.Stop.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color"))]
    pub fn color(&self) -> Color {
        match self.absent {}
    }

    /// Sets `SwiftUI.Gradient.Stop.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color", set))]
    pub fn set_color(&mut self, value: &Color) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Gradient.Stop.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location"))]
    pub fn location(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.Gradient.Stop.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location", set))]
    pub fn set_location(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Gradient.Stop.init(color:location:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(color:location:)"))]
    pub fn with_color_location(platform: Platform, color: &Color, location: f64) -> GradientStop {
        let _ = (color, location);
        platform.never()
    }

    /// `SwiftUI.Gradient.Stop.hashValue`.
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

    /// `SwiftUI.GraphicalDatePickerStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &DatePickerStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.GraphicsContext`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.GraphicsContext"))]
pub struct GraphicsContext {
    pub(crate) absent: Absent,
}

impl Clone for GraphicsContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GraphicsContext {
    /// `SwiftUI.GraphicsContext.opacity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "opacity"))]
    pub fn opacity(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.GraphicsContext.opacity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "opacity", set))]
    pub fn set_opacity(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.blendMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "blendMode"))]
    pub fn blend_mode(&self) -> GraphicsContextBlendMode {
        match self.absent {}
    }

    /// Sets `SwiftUI.GraphicsContext.blendMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "blendMode", set))]
    pub fn set_blend_mode(&mut self, value: &GraphicsContextBlendMode) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.environment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "environment"))]
    pub fn environment(&self) -> EnvironmentValues {
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.transform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transform"))]
    pub fn transform(&self) -> CgAffineTransform {
        match self.absent {}
    }

    /// Sets `SwiftUI.GraphicsContext.transform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transform", set))]
    pub fn set_transform(&mut self, value: CgAffineTransform) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.scaleBy(x:y:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scaleBy(x:y:)"))]
    pub fn scale_by(&mut self, x: f64, y: f64) {
        let _ = (x, y);
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.translateBy(x:y:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "translateBy(x:y:)"))]
    pub fn translate_by(&mut self, x: f64, y: f64) {
        let _ = (x, y);
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.rotate(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rotate(by:)"))]
    pub fn rotate(&mut self, angle: &Angle) {
        let _ = angle;
        match self.absent {}
    }
}
