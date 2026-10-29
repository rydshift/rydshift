// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUICore.GraphicsContext.Filter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.GraphicsContext.Filter")
)]
pub struct GraphicsContextFilter {
    pub(crate) absent: Absent,
}

impl Clone for GraphicsContextFilter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GraphicsContextFilter {
    /// `SwiftUICore.GraphicsContext.Filter.projectionTransform(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "projectionTransform(_:)")
    )]
    pub fn projection_transform(
        platform: Platform,
        matrix: &ProjectionTransform,
    ) -> GraphicsContextFilter {
        let _ = matrix;
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.Filter.shadow(color:radius:x:y:blendMode:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "shadow(color:radius:x:y:blendMode:options:)")
    )]
    pub fn shadow(
        platform: Platform,
        color: &Color,
        radius: f64,
        x: f64,
        y: f64,
        blend_mode: &GraphicsContextBlendMode,
        options: &GraphicsContextShadowOptions,
    ) -> GraphicsContextFilter {
        let _ = (color, radius, x, y, blend_mode, options);
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.Filter.colorMultiply(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "colorMultiply(_:)"))]
    pub fn color_multiply(platform: Platform, color: &Color) -> GraphicsContextFilter {
        let _ = color;
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.Filter.colorMatrix(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "colorMatrix(_:)"))]
    pub fn color_matrix(platform: Platform, matrix: &ColorMatrix) -> GraphicsContextFilter {
        let _ = matrix;
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.Filter.hueRotation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "hueRotation(_:)"))]
    pub fn hue_rotation(platform: Platform, angle: &Angle) -> GraphicsContextFilter {
        let _ = angle;
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.Filter.saturation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "saturation(_:)"))]
    pub fn saturation(platform: Platform, amount: f64) -> GraphicsContextFilter {
        let _ = amount;
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.Filter.brightness(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "brightness(_:)"))]
    pub fn brightness(platform: Platform, amount: f64) -> GraphicsContextFilter {
        let _ = amount;
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.Filter.contrast(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "contrast(_:)"))]
    pub fn contrast(platform: Platform, amount: f64) -> GraphicsContextFilter {
        let _ = amount;
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.Filter.colorInvert(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "colorInvert(_:)"))]
    pub fn color_invert(platform: Platform, amount: f64) -> GraphicsContextFilter {
        let _ = amount;
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.Filter.grayscale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "grayscale(_:)"))]
    pub fn grayscale(platform: Platform, amount: f64) -> GraphicsContextFilter {
        let _ = amount;
        platform.never()
    }
}

impl GraphicsContextFilter {
    /// `SwiftUICore.GraphicsContext.Filter.luminanceToAlpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "luminanceToAlpha"))]
    pub fn luminance_to_alpha(platform: Platform) -> GraphicsContextFilter {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.Filter.blur(radius:options:)`.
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

    /// `SwiftUICore.GraphicsContext.Filter.alphaThreshold(min:max:color:)`.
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

    /// `SwiftUICore.GraphicsContext.Filter.colorShader(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "colorShader(_:)"))]
    pub fn color_shader(platform: Platform, shader: &Shader) -> GraphicsContextFilter {
        let _ = shader;
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.Filter.distortionShader(_:maxSampleOffset:)`.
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

    /// `SwiftUICore.GraphicsContext.Filter.layerShader(_:maxSampleOffset:)`.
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

/// `SwiftUICore.GraphicsContext.FilterOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.GraphicsContext.FilterOptions")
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
    /// `SwiftUICore.GraphicsContext.FilterOptions.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> u32 {
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.FilterOptions.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: u32) -> GraphicsContextFilterOptions {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.FilterOptions.linearColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "linearColor"))]
    pub fn linear_color(platform: Platform) -> GraphicsContextFilterOptions {
        platform.never()
    }
}

/// `SwiftUICore.GraphicsContext.GradientOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.GraphicsContext.GradientOptions")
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
