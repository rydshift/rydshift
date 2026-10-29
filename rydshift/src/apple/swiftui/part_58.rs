// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl GraphicsContextBlurOptions {
    /// `SwiftUI.GraphicsContext.BlurOptions.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> u32 {
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.BlurOptions.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: u32) -> GraphicsContextBlurOptions {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlurOptions.opaque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "opaque"))]
    pub fn opaque(platform: Platform) -> GraphicsContextBlurOptions {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlurOptions.dithersResult`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "dithersResult"))]
    pub fn dithers_result(platform: Platform) -> GraphicsContextBlurOptions {
        platform.never()
    }
}

/// `SwiftUI.GraphicsContext.ClipOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GraphicsContext.ClipOptions")
)]
pub struct GraphicsContextClipOptions {
    pub(crate) absent: Absent,
}

impl Clone for GraphicsContextClipOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GraphicsContextClipOptions {
    /// `SwiftUI.GraphicsContext.ClipOptions.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> u32 {
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.ClipOptions.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: u32) -> GraphicsContextClipOptions {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.ClipOptions.inverse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inverse"))]
    pub fn inverse(platform: Platform) -> GraphicsContextClipOptions {
        platform.never()
    }
}

/// `SwiftUI.GraphicsContext.Filter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GraphicsContext.Filter")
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
    /// `SwiftUI.GraphicsContext.Filter.projectionTransform(_:)`.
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

    /// `SwiftUI.GraphicsContext.Filter.shadow(color:radius:x:y:blendMode:options:)`.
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

    /// `SwiftUI.GraphicsContext.Filter.colorMultiply(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "colorMultiply(_:)"))]
    pub fn color_multiply(platform: Platform, color: &Color) -> GraphicsContextFilter {
        let _ = color;
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.Filter.colorMatrix(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "colorMatrix(_:)"))]
    pub fn color_matrix(platform: Platform, matrix: &ColorMatrix) -> GraphicsContextFilter {
        let _ = matrix;
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.Filter.hueRotation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "hueRotation(_:)"))]
    pub fn hue_rotation(platform: Platform, angle: &Angle) -> GraphicsContextFilter {
        let _ = angle;
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.Filter.saturation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "saturation(_:)"))]
    pub fn saturation(platform: Platform, amount: f64) -> GraphicsContextFilter {
        let _ = amount;
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.Filter.brightness(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "brightness(_:)"))]
    pub fn brightness(platform: Platform, amount: f64) -> GraphicsContextFilter {
        let _ = amount;
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.Filter.contrast(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "contrast(_:)"))]
    pub fn contrast(platform: Platform, amount: f64) -> GraphicsContextFilter {
        let _ = amount;
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.Filter.colorInvert(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "colorInvert(_:)"))]
    pub fn color_invert(platform: Platform, amount: f64) -> GraphicsContextFilter {
        let _ = amount;
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.Filter.grayscale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "grayscale(_:)"))]
    pub fn grayscale(platform: Platform, amount: f64) -> GraphicsContextFilter {
        let _ = amount;
        platform.never()
    }
}
