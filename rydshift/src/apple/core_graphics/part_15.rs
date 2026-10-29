// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CgImage {
    /// `CoreGraphics.CGImage.copy(maskingColorComponents:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "copy(maskingColorComponents:)",
            measured = "maskingColorComponents"
        )
    )]
    pub fn copy_masking_color_components(&self, components: &[f64]) -> Option<CgImage> {
        let _ = components;
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.copy()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "copy()"))]
    pub fn copy(&self) -> Option<CgImage> {
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.cropping(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cropping(to:)"))]
    pub fn cropping(&self, rect: CgRect) -> Option<CgImage> {
        let _ = rect;
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.masking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "masking(_:)"))]
    pub fn masking(&self, mask: &CgImage) -> Option<CgImage> {
        let _ = mask;
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.copy(colorSpace:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "copy(colorSpace:)"))]
    pub fn copy_color_space(&self, space: &CgColorSpace) -> Option<CgImage> {
        let _ = space;
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.contentHeadroom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentHeadroom"))]
    pub fn content_headroom(&self) -> f32 {
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.calculatedContentHeadroom`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "calculatedContentHeadroom",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn calculated_content_headroom(&self, since: Since26_0) -> f32 {
        let _ = since;
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.contentAverageLightLevel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "contentAverageLightLevel",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn content_average_light_level(&self, since: Since26_0) -> f32 {
        let _ = since;
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.calculatedContentAverageLightLevel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "calculatedContentAverageLightLevel",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn calculated_content_average_light_level(&self, since: Since26_0) -> f32 {
        let _ = since;
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.copy(contentAverageLightLevel:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "copy(contentAverageLightLevel:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn copy_content_average_light_level(&self, since: Since26_0, avll: f32) -> Option<CgImage> {
        let _ = (since, avll);
        match self.absent {}
    }
}

impl CgImage {
    /// `CoreGraphics.CGImage.copyWithCalculatedHDRStats()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "copyWithCalculatedHDRStats()",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn copy_with_calculated_hdr_stats(&self, since: Since26_0) -> Option<CgImage> {
        let _ = since;
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.isMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMask"))]
    pub fn is_mask(&self) -> bool {
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.width`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "width"))]
    pub fn width(&self) -> isize {
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.height`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "height"))]
    pub fn height(&self) -> isize {
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.bitsPerComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bitsPerComponent"))]
    pub fn bits_per_component(&self) -> isize {
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.bitsPerPixel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bitsPerPixel"))]
    pub fn bits_per_pixel(&self) -> isize {
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.bytesPerRow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bytesPerRow"))]
    pub fn bytes_per_row(&self) -> isize {
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.colorSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorSpace"))]
    pub fn color_space(&self) -> Option<CgColorSpace> {
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.alphaInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alphaInfo"))]
    pub fn alpha_info(&self) -> CgImageAlphaInfo {
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.dataProvider`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataProvider"))]
    pub fn data_provider(&self) -> Option<CgDataProvider> {
        match self.absent {}
    }
}

impl CgImage {
    /// `CoreGraphics.CGImage.shouldInterpolate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shouldInterpolate"))]
    pub fn should_interpolate(&self) -> bool {
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.renderingIntent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "renderingIntent"))]
    pub fn rendering_intent(&self) -> CgColorRenderingIntent {
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.bitmapInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bitmapInfo"))]
    pub fn bitmap_info(&self) -> CgBitmapInfo {
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.byteOrderInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "byteOrderInfo"))]
    pub fn byte_order_info(&self) -> CgImageByteOrderInfo {
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.pixelFormatInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pixelFormatInfo"))]
    pub fn pixel_format_info(&self) -> CgImagePixelFormatInfo {
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.shouldToneMap`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shouldToneMap"))]
    pub fn should_tone_map(&self) -> bool {
        match self.absent {}
    }

    /// `CoreGraphics.CGImage.containsImageSpecificToneMappingMetadata`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "containsImageSpecificToneMappingMetadata")
    )]
    pub fn contains_image_specific_tone_mapping_metadata(&self) -> bool {
        match self.absent {}
    }
}

/// `CoreGraphics.CGImageAlphaInfo`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "CoreGraphics.CGImageAlphaInfo"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgImageAlphaInfo(pub u32);
