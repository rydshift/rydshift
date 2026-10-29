// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl GraphicsContextGradientOptions {
    /// `SwiftUICore.GraphicsContext.GradientOptions.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> u32 {
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.GradientOptions.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: u32) -> GraphicsContextGradientOptions {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.GradientOptions.repeat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "repeat"))]
    pub fn repeat(platform: Platform) -> GraphicsContextGradientOptions {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.GradientOptions.mirror`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "mirror"))]
    pub fn mirror(platform: Platform) -> GraphicsContextGradientOptions {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.GradientOptions.linearColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "linearColor"))]
    pub fn linear_color(platform: Platform) -> GraphicsContextGradientOptions {
        platform.never()
    }
}

/// `SwiftUICore.GraphicsContext.ResolvedImage`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.GraphicsContext.ResolvedImage")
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
    /// `SwiftUICore.GraphicsContext.ResolvedImage.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size"))]
    pub fn size(&self) -> CgSize {
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.ResolvedImage.baseline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseline"))]
    pub fn baseline(&self) -> f64 {
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.ResolvedImage.shading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shading"))]
    pub fn shading(&self) -> Option<GraphicsContextShading> {
        match self.absent {}
    }

    /// Sets `SwiftUICore.GraphicsContext.ResolvedImage.shading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shading", set))]
    pub fn set_shading(&mut self, value: Option<&GraphicsContextShading>) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUICore.GraphicsContext.ResolvedSymbol`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.GraphicsContext.ResolvedSymbol")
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
    /// `SwiftUICore.GraphicsContext.ResolvedSymbol.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size"))]
    pub fn size(&self) -> CgSize {
        match self.absent {}
    }
}

/// `SwiftUICore.GraphicsContext.ResolvedText`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.GraphicsContext.ResolvedText")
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
    /// `SwiftUICore.GraphicsContext.ResolvedText.shading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shading"))]
    pub fn shading(&self) -> GraphicsContextShading {
        match self.absent {}
    }

    /// Sets `SwiftUICore.GraphicsContext.ResolvedText.shading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shading", set))]
    pub fn set_shading(&mut self, value: &GraphicsContextShading) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.ResolvedText.measure(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "measure(in:)"))]
    pub fn measure(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.ResolvedText.firstBaseline(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "firstBaseline(in:)"))]
    pub fn first_baseline(&self, size: CgSize) -> f64 {
        let _ = size;
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.ResolvedText.lastBaseline(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lastBaseline(in:)"))]
    pub fn last_baseline(&self, size: CgSize) -> f64 {
        let _ = size;
        match self.absent {}
    }
}

/// `SwiftUICore.GraphicsContext.Shading`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.GraphicsContext.Shading")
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
