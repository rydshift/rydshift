// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.GraphicsContext.ResolvedText`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GraphicsContext.ResolvedText")
)]
pub struct GraphicsContextResolvedText {
    pub(crate) absent: Absent,
}

impl Clone for GraphicsContextResolvedText {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GraphicsContextResolvedText {
    /// `SwiftUI.GraphicsContext.ResolvedText.shading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shading"))]
    pub fn shading(&self) -> GraphicsContextShading {
        match self.absent {}
    }

    /// Sets `SwiftUI.GraphicsContext.ResolvedText.shading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shading", set))]
    pub fn set_shading(&mut self, value: &GraphicsContextShading) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.ResolvedText.measure(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "measure(in:)"))]
    pub fn measure(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.ResolvedText.firstBaseline(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "firstBaseline(in:)"))]
    pub fn first_baseline(&self, size: CgSize) -> f64 {
        let _ = size;
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.ResolvedText.lastBaseline(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lastBaseline(in:)"))]
    pub fn last_baseline(&self, size: CgSize) -> f64 {
        let _ = size;
        match self.absent {}
    }
}

/// `SwiftUI.GraphicsContext.Shading`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GraphicsContext.Shading")
)]
pub struct GraphicsContextShading {
    pub(crate) absent: Absent,
}

impl Clone for GraphicsContextShading {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GraphicsContextShading {
    /// `SwiftUI.GraphicsContext.Shading.backdrop`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "backdrop"))]
    pub fn backdrop(platform: Platform) -> GraphicsContextShading {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.Shading.foreground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "foreground"))]
    pub fn foreground(platform: Platform) -> GraphicsContextShading {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.Shading.palette(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "palette(_:)"))]
    pub fn palette(
        platform: Platform,
        array: &[&GraphicsContextShading],
    ) -> GraphicsContextShading {
        let _ = array;
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.Shading.color(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "color(_:)"))]
    pub fn color(platform: Platform, color: &Color) -> GraphicsContextShading {
        let _ = color;
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.Shading.color(_:red:green:blue:opacity:)`.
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

    /// `SwiftUI.GraphicsContext.Shading.color(_:white:opacity:)`.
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

    /// `SwiftUI.GraphicsContext.Shading.shader(_:bounds:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "shader(_:bounds:)"))]
    pub fn shader(platform: Platform, shader: &Shader, bounds: CgRect) -> GraphicsContextShading {
        let _ = (shader, bounds);
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.Shading.meshGradient(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "meshGradient(_:)"))]
    pub fn mesh_gradient(platform: Platform, mesh: &MeshGradient) -> GraphicsContextShading {
        let _ = mesh;
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.Shading.linearGradient(_:startPoint:endPoint:options:)`.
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

    /// `SwiftUI.GraphicsContext.Shading.radialGradient(_:center:startRadius:endRadius:options:)`.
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
    /// `SwiftUI.GraphicsContext.Shading.conicGradient(_:center:angle:options:)`.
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

    /// `SwiftUI.GraphicsContext.Shading.tiledImage(_:origin:sourceRect:scale:)`.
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

/// `SwiftUI.GraphicsContext.ShadowOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GraphicsContext.ShadowOptions")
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
