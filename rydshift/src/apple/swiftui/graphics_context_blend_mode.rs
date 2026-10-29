// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.GraphicsContext.BlendMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GraphicsContext.BlendMode")
)]
pub struct GraphicsContextBlendMode {
    pub(crate) absent: Absent,
}

impl Clone for GraphicsContextBlendMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GraphicsContextBlendMode {
    /// `SwiftUI.GraphicsContext.BlendMode.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> i32 {
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.BlendMode.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: i32) -> GraphicsContextBlendMode {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.normal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "normal"))]
    pub fn normal(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.multiply`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "multiply"))]
    pub fn multiply(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.screen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "screen"))]
    pub fn screen(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.overlay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "overlay"))]
    pub fn overlay(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.darken`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "darken"))]
    pub fn darken(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.lighten`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lighten"))]
    pub fn lighten(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.colorDodge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "colorDodge"))]
    pub fn color_dodge(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.colorBurn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "colorBurn"))]
    pub fn color_burn(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }
}

impl GraphicsContextBlendMode {
    /// `SwiftUI.GraphicsContext.BlendMode.softLight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "softLight"))]
    pub fn soft_light(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.hardLight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hardLight"))]
    pub fn hard_light(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.difference`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "difference"))]
    pub fn difference(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.exclusion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "exclusion"))]
    pub fn exclusion(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.hue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hue"))]
    pub fn hue(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.saturation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "saturation"))]
    pub fn saturation(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "color"))]
    pub fn color(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.luminosity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "luminosity"))]
    pub fn luminosity(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.clear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "clear"))]
    pub fn clear(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.copy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "copy"))]
    pub fn copy(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }
}

impl GraphicsContextBlendMode {
    /// `SwiftUI.GraphicsContext.BlendMode.sourceIn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sourceIn"))]
    pub fn source_in(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.sourceOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sourceOut"))]
    pub fn source_out(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.sourceAtop`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sourceAtop"))]
    pub fn source_atop(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.destinationOver`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "destinationOver"))]
    pub fn destination_over(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.destinationIn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "destinationIn"))]
    pub fn destination_in(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.destinationOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "destinationOut"))]
    pub fn destination_out(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.destinationAtop`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "destinationAtop"))]
    pub fn destination_atop(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.xor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "xor"))]
    pub fn xor(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.plusDarker`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "plusDarker"))]
    pub fn plus_darker(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.BlendMode.plusLighter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "plusLighter"))]
    pub fn plus_lighter(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }
}

/// `SwiftUI.GraphicsContext.BlurOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GraphicsContext.BlurOptions")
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
