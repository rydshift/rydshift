// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CgContext {
    /// `CoreGraphics.CGContext.setShouldSubpixelQuantizeFonts(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setShouldSubpixelQuantizeFonts(_:)")
    )]
    pub fn set_should_subpixel_quantize_fonts(&self, should_subpixel_quantize_fonts: bool) {
        let _ = should_subpixel_quantize_fonts;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setAllowsFontSubpixelQuantization(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAllowsFontSubpixelQuantization(_:)")
    )]
    pub fn set_allows_font_subpixel_quantization(&self, allows_font_subpixel_quantization: bool) {
        let _ = allows_font_subpixel_quantization;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.endTransparencyLayer()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endTransparencyLayer()"))]
    pub fn end_transparency_layer(&self) {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.userSpaceToDeviceSpaceTransform`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "userSpaceToDeviceSpaceTransform")
    )]
    pub fn user_space_to_device_space_transform(&self) -> CgAffineTransform {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.convertToDeviceSpace(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertToDeviceSpace(_:)"))]
    pub fn convert_to_device_space_cg_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.convertToUserSpace(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertToUserSpace(_:)"))]
    pub fn convert_to_user_space_cg_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.convertToDeviceSpace(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertToDeviceSpace(_:)"))]
    pub fn convert_to_device_space_cg_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.convertToUserSpace(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertToUserSpace(_:)"))]
    pub fn convert_to_user_space_cg_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.convertToDeviceSpace(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertToDeviceSpace(_:)"))]
    pub fn convert_to_device_space_cg_rect(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.convertToUserSpace(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertToUserSpace(_:)"))]
    pub fn convert_to_user_space_cg_rect(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }
}

impl CgContext {
    /// `CoreGraphics.CGContext.width`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "width"))]
    pub fn width(&self) -> isize {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.height`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "height"))]
    pub fn height(&self) -> isize {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.bitsPerComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bitsPerComponent"))]
    pub fn bits_per_component(&self) -> isize {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.bitsPerPixel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bitsPerPixel"))]
    pub fn bits_per_pixel(&self) -> isize {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.bytesPerRow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bytesPerRow"))]
    pub fn bytes_per_row(&self) -> isize {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.colorSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorSpace"))]
    pub fn color_space(&self) -> Option<CgColorSpace> {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.alphaInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alphaInfo"))]
    pub fn alpha_info(&self) -> CgImageAlphaInfo {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.bitmapInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bitmapInfo"))]
    pub fn bitmap_info(&self) -> CgBitmapInfo {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.makeImage()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeImage()"))]
    pub fn make_image(&self) -> Option<CgImage> {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.closePDF()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "closePDF()"))]
    pub fn close_pdf(&self) {
        match self.absent {}
    }
}

impl CgContext {
    /// `CoreGraphics.CGContext.endPDFPage()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endPDFPage()"))]
    pub fn end_pdf_page(&self) {
        match self.absent {}
    }
}

/// `CoreGraphics.CGDataConsumer`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "CoreGraphics.CGDataConsumer"))]
pub struct CgDataConsumer {
    pub(crate) absent: Absent,
}

impl Clone for CgDataConsumer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgDataConsumer {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgDataConsumer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `CoreGraphics.CGDataConsumerCallbacks`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "CoreGraphics.CGDataConsumerCallbacks")
)]
pub struct CgDataConsumerCallbacks {
    pub(crate) absent: Absent,
}

impl Clone for CgDataConsumerCallbacks {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgDataConsumerCallbacks {
    /// `CoreGraphics.CGDataConsumerCallbacks.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> CgDataConsumerCallbacks {
        platform.never()
    }
}

/// `CoreGraphics.CGDataProvider`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "CoreGraphics.CGDataProvider"))]
pub struct CgDataProvider {
    pub(crate) absent: Absent,
}

impl Clone for CgDataProvider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgDataProvider {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgDataProvider) -> bool {
        let _ = other;
        match self.absent {}
    }
}
