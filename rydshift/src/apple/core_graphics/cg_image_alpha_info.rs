// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `CoreGraphics.CGImageAlphaInfo`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "CoreGraphics.CGImageAlphaInfo"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgImageAlphaInfo(pub u32);

impl CgImageAlphaInfo {
    /// `CoreGraphics.CGImageAlphaInfo.none`.
    pub const NONE: CgImageAlphaInfo = CgImageAlphaInfo(0);

    /// `CoreGraphics.CGImageAlphaInfo.premultipliedLast`.
    pub const PREMULTIPLIED_LAST: CgImageAlphaInfo = CgImageAlphaInfo(1);

    /// `CoreGraphics.CGImageAlphaInfo.premultipliedFirst`.
    pub const PREMULTIPLIED_FIRST: CgImageAlphaInfo = CgImageAlphaInfo(2);

    /// `CoreGraphics.CGImageAlphaInfo.last`.
    pub const LAST: CgImageAlphaInfo = CgImageAlphaInfo(3);

    /// `CoreGraphics.CGImageAlphaInfo.first`.
    pub const FIRST: CgImageAlphaInfo = CgImageAlphaInfo(4);

    /// `CoreGraphics.CGImageAlphaInfo.noneSkipLast`.
    pub const NONE_SKIP_LAST: CgImageAlphaInfo = CgImageAlphaInfo(5);

    /// `CoreGraphics.CGImageAlphaInfo.noneSkipFirst`.
    pub const NONE_SKIP_FIRST: CgImageAlphaInfo = CgImageAlphaInfo(6);

    /// `CoreGraphics.CGImageAlphaInfo.alphaOnly`.
    pub const ALPHA_ONLY: CgImageAlphaInfo = CgImageAlphaInfo(7);
}

/// `CoreGraphics.CGImageByteOrderInfo`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "CoreGraphics.CGImageByteOrderInfo")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgImageByteOrderInfo(pub u32);

impl CgImageByteOrderInfo {
    /// `CoreGraphics.CGImageByteOrderInfo.orderDefault`.
    pub const ORDER_DEFAULT: CgImageByteOrderInfo = CgImageByteOrderInfo(0);

    /// `CoreGraphics.CGImageByteOrderInfo.order16Little`.
    pub const ORDER_16_LITTLE: CgImageByteOrderInfo = CgImageByteOrderInfo(4096);

    /// `CoreGraphics.CGImageByteOrderInfo.order32Little`.
    pub const ORDER_32_LITTLE: CgImageByteOrderInfo = CgImageByteOrderInfo(8192);

    /// `CoreGraphics.CGImageByteOrderInfo.order16Big`.
    pub const ORDER_16_BIG: CgImageByteOrderInfo = CgImageByteOrderInfo(12288);

    /// `CoreGraphics.CGImageByteOrderInfo.order32Big`.
    pub const ORDER_32_BIG: CgImageByteOrderInfo = CgImageByteOrderInfo(16384);
}

/// `CoreGraphics.CGImageComponentInfo`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "CoreGraphics.CGImageComponentInfo")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgImageComponentInfo(pub u32);

impl CgImageComponentInfo {
    /// `CoreGraphics.CGImageComponentInfo.integer`.
    pub const INTEGER: CgImageComponentInfo = CgImageComponentInfo(0);

    /// `CoreGraphics.CGImageComponentInfo.float`.
    pub const FLOAT: CgImageComponentInfo = CgImageComponentInfo(256);
}

/// `CoreGraphics.CGImagePixelFormatInfo`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "CoreGraphics.CGImagePixelFormatInfo")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgImagePixelFormatInfo(pub u32);

impl CgImagePixelFormatInfo {
    /// `CoreGraphics.CGImagePixelFormatInfo.packed`.
    pub const PACKED: CgImagePixelFormatInfo = CgImagePixelFormatInfo(0);

    /// `CoreGraphics.CGImagePixelFormatInfo.RGB555`.
    pub const RGB_555: CgImagePixelFormatInfo = CgImagePixelFormatInfo(65536);

    /// `CoreGraphics.CGImagePixelFormatInfo.RGB565`.
    pub const RGB_565: CgImagePixelFormatInfo = CgImagePixelFormatInfo(131072);

    /// `CoreGraphics.CGImagePixelFormatInfo.RGB101010`.
    pub const RGB_101010: CgImagePixelFormatInfo = CgImagePixelFormatInfo(196608);

    /// `CoreGraphics.CGImagePixelFormatInfo.RGBCIF10`.
    pub const RGBCIF_10: CgImagePixelFormatInfo = CgImagePixelFormatInfo(262144);
}

/// `CoreGraphics.CGInterpolationQuality`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "CoreGraphics.CGInterpolationQuality")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgInterpolationQuality(pub i32);

impl CgInterpolationQuality {
    /// `CoreGraphics.CGInterpolationQuality.default`.
    pub const DEFAULT: CgInterpolationQuality = CgInterpolationQuality(0);

    /// `CoreGraphics.CGInterpolationQuality.none`.
    pub const NONE: CgInterpolationQuality = CgInterpolationQuality(1);

    /// `CoreGraphics.CGInterpolationQuality.low`.
    pub const LOW: CgInterpolationQuality = CgInterpolationQuality(2);

    /// `CoreGraphics.CGInterpolationQuality.medium`.
    pub const MEDIUM: CgInterpolationQuality = CgInterpolationQuality(4);

    /// `CoreGraphics.CGInterpolationQuality.high`.
    pub const HIGH: CgInterpolationQuality = CgInterpolationQuality(3);
}

/// `CoreGraphics.CGLayer`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "CoreGraphics.CGLayer"))]
pub struct CgLayer {
    pub(crate) absent: Absent,
}

impl Clone for CgLayer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgLayer {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgLayer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl CgLayer {
    /// `CoreGraphics.CGLayer.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size"))]
    pub fn size(&self) -> CgSize {
        match self.absent {}
    }

    /// `CoreGraphics.CGLayer.context`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "context"))]
    pub fn context(&self) -> Option<CgContext> {
        match self.absent {}
    }
}

/// `CoreGraphics.CGLineCap`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "CoreGraphics.CGLineCap"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgLineCap(pub i32);

impl CgLineCap {
    /// `CoreGraphics.CGLineCap.butt`.
    pub const BUTT: CgLineCap = CgLineCap(0);

    /// `CoreGraphics.CGLineCap.round`.
    pub const ROUND: CgLineCap = CgLineCap(1);

    /// `CoreGraphics.CGLineCap.square`.
    pub const SQUARE: CgLineCap = CgLineCap(2);
}

/// `CoreGraphics.CGLineJoin`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "CoreGraphics.CGLineJoin"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgLineJoin(pub i32);

impl CgLineJoin {
    /// `CoreGraphics.CGLineJoin.miter`.
    pub const MITER: CgLineJoin = CgLineJoin(0);

    /// `CoreGraphics.CGLineJoin.round`.
    pub const ROUND: CgLineJoin = CgLineJoin(1);

    /// `CoreGraphics.CGLineJoin.bevel`.
    pub const BEVEL: CgLineJoin = CgLineJoin(2);
}
