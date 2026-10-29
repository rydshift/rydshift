// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl GraphicsContextBlendMode {
    /// `SwiftUICore.GraphicsContext.BlendMode.softLight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "softLight"))]
    pub fn soft_light(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.hardLight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hardLight"))]
    pub fn hard_light(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.difference`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "difference"))]
    pub fn difference(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.exclusion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "exclusion"))]
    pub fn exclusion(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.hue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hue"))]
    pub fn hue(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.saturation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "saturation"))]
    pub fn saturation(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "color"))]
    pub fn color(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.luminosity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "luminosity"))]
    pub fn luminosity(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.clear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "clear"))]
    pub fn clear(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.copy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "copy"))]
    pub fn copy(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }
}

impl GraphicsContextBlendMode {
    /// `SwiftUICore.GraphicsContext.BlendMode.sourceIn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sourceIn"))]
    pub fn source_in(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.sourceOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sourceOut"))]
    pub fn source_out(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.sourceAtop`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sourceAtop"))]
    pub fn source_atop(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.destinationOver`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "destinationOver"))]
    pub fn destination_over(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.destinationIn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "destinationIn"))]
    pub fn destination_in(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.destinationOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "destinationOut"))]
    pub fn destination_out(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.destinationAtop`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "destinationAtop"))]
    pub fn destination_atop(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.xor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "xor"))]
    pub fn xor(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.plusDarker`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "plusDarker"))]
    pub fn plus_darker(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.plusLighter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "plusLighter"))]
    pub fn plus_lighter(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }
}

/// `SwiftUICore.GraphicsContext.BlurOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.GraphicsContext.BlurOptions")
)]
pub struct GraphicsContextBlurOptions {
    pub(crate) absent: Absent,
}

impl Clone for GraphicsContextBlurOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GraphicsContextBlurOptions {
    /// `SwiftUICore.GraphicsContext.BlurOptions.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> u32 {
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.BlurOptions.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: u32) -> GraphicsContextBlurOptions {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlurOptions.opaque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "opaque"))]
    pub fn opaque(platform: Platform) -> GraphicsContextBlurOptions {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlurOptions.dithersResult`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "dithersResult"))]
    pub fn dithers_result(platform: Platform) -> GraphicsContextBlurOptions {
        platform.never()
    }
}

/// `SwiftUICore.GraphicsContext.ClipOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.GraphicsContext.ClipOptions")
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
    /// `SwiftUICore.GraphicsContext.ClipOptions.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> u32 {
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.ClipOptions.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: u32) -> GraphicsContextClipOptions {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.ClipOptions.inverse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inverse"))]
    pub fn inverse(platform: Platform) -> GraphicsContextClipOptions {
        platform.never()
    }
}
