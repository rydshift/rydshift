// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl GraphicsContextFilter {
    /// `SwiftUI.GraphicsContext.Filter.luminanceToAlpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "luminanceToAlpha"))]
    pub fn luminance_to_alpha(platform: Platform) -> GraphicsContextFilter {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.Filter.blur(radius:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "blur(radius:options:)")
    )]
    pub fn blur(
        platform: Platform,
        radius: f64,
        options: &GraphicsContextBlurOptions,
    ) -> GraphicsContextFilter {
        let _ = (radius, options);
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.Filter.alphaThreshold(min:max:color:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "alphaThreshold(min:max:color:)")
    )]
    pub fn alpha_threshold(
        platform: Platform,
        min: f64,
        max: f64,
        color: &Color,
    ) -> GraphicsContextFilter {
        let _ = (min, max, color);
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.Filter.colorShader(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "colorShader(_:)"))]
    pub fn color_shader(platform: Platform, shader: &Shader) -> GraphicsContextFilter {
        let _ = shader;
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.Filter.distortionShader(_:maxSampleOffset:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "distortionShader(_:maxSampleOffset:)")
    )]
    pub fn distortion_shader(
        platform: Platform,
        shader: &Shader,
        max_sample_offset: CgSize,
    ) -> GraphicsContextFilter {
        let _ = (shader, max_sample_offset);
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.Filter.layerShader(_:maxSampleOffset:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "layerShader(_:maxSampleOffset:)")
    )]
    pub fn layer_shader(
        platform: Platform,
        shader: &Shader,
        max_sample_offset: CgSize,
    ) -> GraphicsContextFilter {
        let _ = (shader, max_sample_offset);
        platform.never()
    }
}

/// `SwiftUI.GraphicsContext.FilterOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GraphicsContext.FilterOptions")
)]
pub struct GraphicsContextFilterOptions {
    pub(crate) absent: Absent,
}

impl Clone for GraphicsContextFilterOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GraphicsContextFilterOptions {
    /// `SwiftUI.GraphicsContext.FilterOptions.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> u32 {
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.FilterOptions.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: u32) -> GraphicsContextFilterOptions {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.FilterOptions.linearColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "linearColor"))]
    pub fn linear_color(platform: Platform) -> GraphicsContextFilterOptions {
        platform.never()
    }
}

/// `SwiftUI.GraphicsContext.GradientOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GraphicsContext.GradientOptions")
)]
pub struct GraphicsContextGradientOptions {
    pub(crate) absent: Absent,
}

impl Clone for GraphicsContextGradientOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GraphicsContextGradientOptions {
    /// `SwiftUI.GraphicsContext.GradientOptions.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> u32 {
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.GradientOptions.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: u32) -> GraphicsContextGradientOptions {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.GradientOptions.repeat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "repeat"))]
    pub fn repeat(platform: Platform) -> GraphicsContextGradientOptions {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.GradientOptions.mirror`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "mirror"))]
    pub fn mirror(platform: Platform) -> GraphicsContextGradientOptions {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.GradientOptions.linearColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "linearColor"))]
    pub fn linear_color(platform: Platform) -> GraphicsContextGradientOptions {
        platform.never()
    }
}

/// `SwiftUI.GraphicsContext.ResolvedImage`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GraphicsContext.ResolvedImage")
)]
pub struct GraphicsContextResolvedImage {
    pub(crate) absent: Absent,
}

impl Clone for GraphicsContextResolvedImage {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GraphicsContextResolvedImage {
    /// `SwiftUI.GraphicsContext.ResolvedImage.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size"))]
    pub fn size(&self) -> CgSize {
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.ResolvedImage.baseline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseline"))]
    pub fn baseline(&self) -> f64 {
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.ResolvedImage.shading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shading"))]
    pub fn shading(&self) -> Option<GraphicsContextShading> {
        match self.absent {}
    }

    /// Sets `SwiftUI.GraphicsContext.ResolvedImage.shading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shading", set))]
    pub fn set_shading(&mut self, value: Option<&GraphicsContextShading>) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.GraphicsContext.ResolvedSymbol`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GraphicsContext.ResolvedSymbol")
)]
pub struct GraphicsContextResolvedSymbol {
    pub(crate) absent: Absent,
}

impl Clone for GraphicsContextResolvedSymbol {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GraphicsContextResolvedSymbol {
    /// `SwiftUI.GraphicsContext.ResolvedSymbol.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size"))]
    pub fn size(&self) -> CgSize {
        match self.absent {}
    }
}
