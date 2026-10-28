// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CgColor {
    /// `CoreGraphics.CGColor.white`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "white", available = "macOS 15.0")
    )]
    pub fn white(platform: Platform) -> CgColor {
        platform.never()
    }

    /// `CoreGraphics.CGColor.black`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "black", available = "macOS 15.0")
    )]
    pub fn black(platform: Platform) -> CgColor {
        platform.never()
    }

    /// `CoreGraphics.CGColor.clear`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "clear", available = "macOS 15.0")
    )]
    pub fn clear(platform: Platform) -> CgColor {
        platform.never()
    }

    /// `CoreGraphics.CGColor.init(gray:alpha:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(gray:alpha:)"))]
    pub fn with_gray_alpha(platform: Platform, gray: f64, alpha: f64) -> CgColor {
        let _ = (gray, alpha);
        platform.never()
    }

    /// `CoreGraphics.CGColor.init(red:green:blue:alpha:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(red:green:blue:alpha:)"))]
    pub fn with_red_green_blue_alpha(
        platform: Platform,
        red: f64,
        green: f64,
        blue: f64,
        alpha: f64,
    ) -> CgColor {
        let _ = (red, green, blue, alpha);
        platform.never()
    }

    /// `CoreGraphics.CGColor.init(genericCMYKCyan:magenta:yellow:black:alpha:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(genericCMYKCyan:magenta:yellow:black:alpha:)")
    )]
    pub fn with_generic_cmyk_cyan_magenta_yellow_black_alpha(
        platform: Platform,
        cyan: f64,
        magenta: f64,
        yellow: f64,
        black: f64,
        alpha: f64,
    ) -> CgColor {
        let _ = (cyan, magenta, yellow, black, alpha);
        platform.never()
    }

    /// `CoreGraphics.CGColor.init(genericGrayGamma2_2Gray:alpha:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(genericGrayGamma2_2Gray:alpha:)")
    )]
    pub fn with_generic_gray_gamma2_2_gray_alpha(
        platform: Platform,
        gray: f64,
        alpha: f64,
    ) -> CgColor {
        let _ = (gray, alpha);
        platform.never()
    }

    /// `CoreGraphics.CGColor.init(srgbRed:green:blue:alpha:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(srgbRed:green:blue:alpha:)")
    )]
    pub fn with_srgb_red_green_blue_alpha(
        platform: Platform,
        red: f64,
        green: f64,
        blue: f64,
        alpha: f64,
    ) -> CgColor {
        let _ = (red, green, blue, alpha);
        platform.never()
    }

    /// `CoreGraphics.CGColor.contentHeadroom`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "contentHeadroom",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn content_headroom(&self, since: Since26_0) -> f32 {
        let _ = since;
        match self.absent {}
    }

    /// `CoreGraphics.CGColor.copy()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "copy()"))]
    pub fn copy(&self) -> Option<CgColor> {
        match self.absent {}
    }
}

impl CgColor {
    /// `CoreGraphics.CGColor.copy(alpha:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "copy(alpha:)"))]
    pub fn copy_alpha(&self, alpha: f64) -> Option<CgColor> {
        let _ = alpha;
        match self.absent {}
    }

    /// `CoreGraphics.CGColor.numberOfComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfComponents"))]
    pub fn number_of_components(&self) -> isize {
        match self.absent {}
    }

    /// `CoreGraphics.CGColor.alpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alpha"))]
    pub fn alpha(&self) -> f64 {
        match self.absent {}
    }

    /// `CoreGraphics.CGColor.colorSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorSpace"))]
    pub fn color_space(&self) -> Option<CgColorSpace> {
        match self.absent {}
    }

    /// `CoreGraphics.CGColor.pattern`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pattern"))]
    pub fn pattern(&self) -> Option<CgPattern> {
        match self.absent {}
    }
}

/// `CoreGraphics.CGColorBufferFormat`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(record = "CoreGraphics.CGColorBufferFormat")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgColorBufferFormat {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "version"))]
    pub version: u32,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "bitmapInfo"))]
    pub bitmap_info: CgBitmapInfo,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "bitsPerComponent"))]
    pub bits_per_component: isize,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "bitsPerPixel"))]
    pub bits_per_pixel: isize,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "bytesPerRow"))]
    pub bytes_per_row: isize,
}

impl CgColorBufferFormat {
    /// `CoreGraphics.CGColorBufferFormat.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> CgColorBufferFormat {
        platform.never()
    }

    /// `CoreGraphics.CGColorBufferFormat.init(version:bitmapInfo:bitsPerComponent:bitsPerPixel:bytesPerRow:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(version:bitmapInfo:bitsPerComponent:bitsPerPixel:bytesPerRow:)"
        )
    )]
    pub fn with_version_bitmap_info_bits_per_component_bits_per_pixel_bytes_per_row(
        platform: Platform,
        version: u32,
        bitmap_info: CgBitmapInfo,
        bits_per_component: isize,
        bits_per_pixel: isize,
        bytes_per_row: isize,
    ) -> CgColorBufferFormat {
        let _ = (
            version,
            bitmap_info,
            bits_per_component,
            bits_per_pixel,
            bytes_per_row,
        );
        platform.never()
    }
}

/// `CoreGraphics.CGColorConversionInfo`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "CoreGraphics.CGColorConversionInfo")
)]
pub struct CgColorConversionInfo {
    pub(crate) absent: Absent,
}

impl Clone for CgColorConversionInfo {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgColorConversionInfo {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgColorConversionInfo) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl CgColorConversionInfo {
    /// `CoreGraphics.CGColorConversionInfo.init(src:dst:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(src:dst:)"))]
    pub fn with_src_dst(
        platform: Platform,
        src: &CgColorSpace,
        dst: &CgColorSpace,
    ) -> Option<CgColorConversionInfo> {
        let _ = (src, dst);
        platform.never()
    }
}
