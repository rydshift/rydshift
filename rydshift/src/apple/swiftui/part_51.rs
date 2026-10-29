// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl GraphicsContextShading {
    /// `SwiftUICore.GraphicsContext.Shading.backdrop`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "backdrop"))]
    pub fn backdrop(platform: Platform) -> GraphicsContextShading {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.Shading.foreground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "foreground"))]
    pub fn foreground(platform: Platform) -> GraphicsContextShading {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.Shading.palette(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "palette(_:)"))]
    pub fn palette(
        platform: Platform,
        array: &[&GraphicsContextShading],
    ) -> GraphicsContextShading {
        let _ = array;
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.Shading.color(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "color(_:)"))]
    pub fn color(platform: Platform, color: &Color) -> GraphicsContextShading {
        let _ = color;
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.Shading.color(_:red:green:blue:opacity:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "color(_:red:green:blue:opacity:)")
    )]
    pub fn color_red_green_blue_opacity(
        platform: Platform,
        color_space: ColorRgbColorSpace,
        red: f64,
        green: f64,
        blue: f64,
        opacity: f64,
    ) -> GraphicsContextShading {
        let _ = (color_space, red, green, blue, opacity);
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.Shading.color(_:white:opacity:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "color(_:white:opacity:)")
    )]
    pub fn color_white_opacity(
        platform: Platform,
        color_space: ColorRgbColorSpace,
        white: f64,
        opacity: f64,
    ) -> GraphicsContextShading {
        let _ = (color_space, white, opacity);
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.Shading.shader(_:bounds:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "shader(_:bounds:)"))]
    pub fn shader(platform: Platform, shader: &Shader, bounds: CgRect) -> GraphicsContextShading {
        let _ = (shader, bounds);
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.Shading.meshGradient(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "meshGradient(_:)"))]
    pub fn mesh_gradient(platform: Platform, mesh: &MeshGradient) -> GraphicsContextShading {
        let _ = mesh;
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.Shading.linearGradient(_:startPoint:endPoint:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "linearGradient(_:startPoint:endPoint:options:)")
    )]
    pub fn linear_gradient(
        platform: Platform,
        gradient: &Gradient,
        start_point: CgPoint,
        end_point: CgPoint,
        options: &GraphicsContextGradientOptions,
    ) -> GraphicsContextShading {
        let _ = (gradient, start_point, end_point, options);
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.Shading.radialGradient(_:center:startRadius:endRadius:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "radialGradient(_:center:startRadius:endRadius:options:)"
        )
    )]
    pub fn radial_gradient(
        platform: Platform,
        gradient: &Gradient,
        center: CgPoint,
        start_radius: f64,
        end_radius: f64,
        options: &GraphicsContextGradientOptions,
    ) -> GraphicsContextShading {
        let _ = (gradient, center, start_radius, end_radius, options);
        platform.never()
    }
}

impl GraphicsContextShading {
    /// `SwiftUICore.GraphicsContext.Shading.conicGradient(_:center:angle:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "conicGradient(_:center:angle:options:)")
    )]
    pub fn conic_gradient(
        platform: Platform,
        gradient: &Gradient,
        center: CgPoint,
        angle: &Angle,
        options: &GraphicsContextGradientOptions,
    ) -> GraphicsContextShading {
        let _ = (gradient, center, angle, options);
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.Shading.tiledImage(_:origin:sourceRect:scale:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "tiledImage(_:origin:sourceRect:scale:)")
    )]
    pub fn tiled_image(
        platform: Platform,
        image: &Image,
        origin: CgPoint,
        source_rect: CgRect,
        scale: f64,
    ) -> GraphicsContextShading {
        let _ = (image, origin, source_rect, scale);
        platform.never()
    }
}

/// `SwiftUICore.GraphicsContext.ShadowOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.GraphicsContext.ShadowOptions")
)]
pub struct GraphicsContextShadowOptions {
    pub(crate) absent: Absent,
}

impl Clone for GraphicsContextShadowOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GraphicsContextShadowOptions {
    /// `SwiftUICore.GraphicsContext.ShadowOptions.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> u32 {
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.ShadowOptions.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: u32) -> GraphicsContextShadowOptions {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.ShadowOptions.shadowAbove`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shadowAbove"))]
    pub fn shadow_above(platform: Platform) -> GraphicsContextShadowOptions {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.ShadowOptions.shadowOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shadowOnly"))]
    pub fn shadow_only(platform: Platform) -> GraphicsContextShadowOptions {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.ShadowOptions.invertsAlpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "invertsAlpha"))]
    pub fn inverts_alpha(platform: Platform) -> GraphicsContextShadowOptions {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.ShadowOptions.disablesGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "disablesGroup"))]
    pub fn disables_group(platform: Platform) -> GraphicsContextShadowOptions {
        platform.never()
    }
}

/// `SwiftUI.GridItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.GridItem"))]
pub struct GridItem {
    pub(crate) absent: Absent,
}

impl Clone for GridItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
