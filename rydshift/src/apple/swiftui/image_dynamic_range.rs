// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUICore.Image.DynamicRange`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.Image.DynamicRange")
)]
pub struct ImageDynamicRange {
    pub(crate) absent: Absent,
}

impl Clone for ImageDynamicRange {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ImageDynamicRange {
    /// `SwiftUICore.Image.DynamicRange.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> ImageDynamicRange {
        platform.never()
    }

    /// `SwiftUICore.Image.DynamicRange.constrainedHigh`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "constrainedHigh"))]
    pub fn constrained_high(platform: Platform) -> ImageDynamicRange {
        platform.never()
    }

    /// `SwiftUICore.Image.DynamicRange.high`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "high"))]
    pub fn high(platform: Platform) -> ImageDynamicRange {
        platform.never()
    }

    /// `SwiftUICore.Image.DynamicRange.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUICore.Image.Interpolation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "SwiftUICore.Image.Interpolation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ImageInterpolation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "low"))]
    Low,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "high"))]
    High,
}

/// `SwiftUICore.Image.Orientation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "SwiftUICore.Image.Orientation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ImageOrientation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "up"))]
    Up,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "upMirrored"))]
    UpMirrored,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "down"))]
    Down,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "downMirrored"))]
    DownMirrored,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leftMirrored"))]
    LeftMirrored,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "right"))]
    Right,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rightMirrored"))]
    RightMirrored,
}

/// `SwiftUICore.ImagePaint`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.ImagePaint"))]
pub struct ImagePaint {
    pub(crate) absent: Absent,
}

impl Clone for ImagePaint {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ImagePaint {
    /// `SwiftUICore.ImagePaint.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Image {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ImagePaint.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&mut self, value: &Image) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ImagePaint.sourceRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceRect"))]
    pub fn source_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ImagePaint.sourceRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceRect", set))]
    pub fn set_source_rect(&mut self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ImagePaint.scale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scale"))]
    pub fn scale(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ImagePaint.scale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scale", set))]
    pub fn set_scale(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ImagePaint.init(image:sourceRect:scale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(image:sourceRect:scale:)"))]
    pub fn with_image_source_rect_scale(
        platform: Platform,
        image: &Image,
        source_rect: CgRect,
        scale: f64,
    ) -> ImagePaint {
        let _ = (image, source_rect, scale);
        platform.never()
    }
}

/// `SwiftUICore.Image.ResizingMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "SwiftUICore.Image.ResizingMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ImageResizingMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tile"))]
    Tile,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "stretch"))]
    Stretch,
}

/// `SwiftUICore.Image.Scale`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.Image.Scale"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ImageScale {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "small"))]
    Small,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "large"))]
    Large,
}

/// `SwiftUICore.Image.TemplateRenderingMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "SwiftUICore.Image.TemplateRenderingMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ImageTemplateRenderingMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "template"))]
    Template,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "original"))]
    Original,
}

/// `SwiftUI.ImportFromDevicesCommands`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.ImportFromDevicesCommands",
        available = "macOS 15.0"
    )
)]
pub struct ImportFromDevicesCommands {
    pub(crate) absent: Absent,
}

impl Clone for ImportFromDevicesCommands {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ImportFromDevicesCommands {
    /// `SwiftUI.ImportFromDevicesCommands.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> ImportFromDevicesCommands {
        platform.never()
    }
}
