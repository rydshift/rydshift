// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `CoreGraphics.CGBitmapLayout`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "CoreGraphics.CGBitmapLayout"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgBitmapLayout(pub u32);

impl CgBitmapLayout {
    /// `CoreGraphics.CGBitmapLayout.alphaOnly`.
    pub const ALPHA_ONLY: CgBitmapLayout = CgBitmapLayout(0);

    /// `CoreGraphics.CGBitmapLayout.gray`.
    pub const GRAY: CgBitmapLayout = CgBitmapLayout(1);

    /// `CoreGraphics.CGBitmapLayout.grayAlpha`.
    pub const GRAY_ALPHA: CgBitmapLayout = CgBitmapLayout(2);

    /// `CoreGraphics.CGBitmapLayout.rgba`.
    pub const RGBA: CgBitmapLayout = CgBitmapLayout(3);

    /// `CoreGraphics.CGBitmapLayout.argb`.
    pub const ARGB: CgBitmapLayout = CgBitmapLayout(4);

    /// `CoreGraphics.CGBitmapLayout.rgbx`.
    pub const RGBX: CgBitmapLayout = CgBitmapLayout(5);

    /// `CoreGraphics.CGBitmapLayout.xrgb`.
    pub const XRGB: CgBitmapLayout = CgBitmapLayout(6);

    /// `CoreGraphics.CGBitmapLayout.bgra`.
    pub const BGRA: CgBitmapLayout = CgBitmapLayout(7);

    /// `CoreGraphics.CGBitmapLayout.bgrx`.
    pub const BGRX: CgBitmapLayout = CgBitmapLayout(8);

    /// `CoreGraphics.CGBitmapLayout.abgr`.
    pub const ABGR: CgBitmapLayout = CgBitmapLayout(9);

    /// `CoreGraphics.CGBitmapLayout.xbgr`.
    pub const XBGR: CgBitmapLayout = CgBitmapLayout(10);

    /// `CoreGraphics.CGBitmapLayout.cmyk`.
    pub const CMYK: CgBitmapLayout = CgBitmapLayout(11);
}

/// `CoreGraphics.CGBlendMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "CoreGraphics.CGBlendMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgBlendMode(pub i32);

impl CgBlendMode {
    /// `CoreGraphics.CGBlendMode.normal`.
    pub const NORMAL: CgBlendMode = CgBlendMode(0);

    /// `CoreGraphics.CGBlendMode.multiply`.
    pub const MULTIPLY: CgBlendMode = CgBlendMode(1);

    /// `CoreGraphics.CGBlendMode.screen`.
    pub const SCREEN: CgBlendMode = CgBlendMode(2);

    /// `CoreGraphics.CGBlendMode.overlay`.
    pub const OVERLAY: CgBlendMode = CgBlendMode(3);

    /// `CoreGraphics.CGBlendMode.darken`.
    pub const DARKEN: CgBlendMode = CgBlendMode(4);

    /// `CoreGraphics.CGBlendMode.lighten`.
    pub const LIGHTEN: CgBlendMode = CgBlendMode(5);

    /// `CoreGraphics.CGBlendMode.colorDodge`.
    pub const COLOR_DODGE: CgBlendMode = CgBlendMode(6);

    /// `CoreGraphics.CGBlendMode.colorBurn`.
    pub const COLOR_BURN: CgBlendMode = CgBlendMode(7);

    /// `CoreGraphics.CGBlendMode.softLight`.
    pub const SOFT_LIGHT: CgBlendMode = CgBlendMode(8);

    /// `CoreGraphics.CGBlendMode.hardLight`.
    pub const HARD_LIGHT: CgBlendMode = CgBlendMode(9);

    /// `CoreGraphics.CGBlendMode.difference`.
    pub const DIFFERENCE: CgBlendMode = CgBlendMode(10);

    /// `CoreGraphics.CGBlendMode.exclusion`.
    pub const EXCLUSION: CgBlendMode = CgBlendMode(11);

    /// `CoreGraphics.CGBlendMode.hue`.
    pub const HUE: CgBlendMode = CgBlendMode(12);

    /// `CoreGraphics.CGBlendMode.saturation`.
    pub const SATURATION: CgBlendMode = CgBlendMode(13);

    /// `CoreGraphics.CGBlendMode.color`.
    pub const COLOR: CgBlendMode = CgBlendMode(14);

    /// `CoreGraphics.CGBlendMode.luminosity`.
    pub const LUMINOSITY: CgBlendMode = CgBlendMode(15);

    /// `CoreGraphics.CGBlendMode.clear`.
    pub const CLEAR: CgBlendMode = CgBlendMode(16);

    /// `CoreGraphics.CGBlendMode.copy`.
    pub const COPY: CgBlendMode = CgBlendMode(17);

    /// `CoreGraphics.CGBlendMode.sourceIn`.
    pub const SOURCE_IN: CgBlendMode = CgBlendMode(18);

    /// `CoreGraphics.CGBlendMode.sourceOut`.
    pub const SOURCE_OUT: CgBlendMode = CgBlendMode(19);

    /// `CoreGraphics.CGBlendMode.sourceAtop`.
    pub const SOURCE_ATOP: CgBlendMode = CgBlendMode(20);

    /// `CoreGraphics.CGBlendMode.destinationOver`.
    pub const DESTINATION_OVER: CgBlendMode = CgBlendMode(21);

    /// `CoreGraphics.CGBlendMode.destinationIn`.
    pub const DESTINATION_IN: CgBlendMode = CgBlendMode(22);

    /// `CoreGraphics.CGBlendMode.destinationOut`.
    pub const DESTINATION_OUT: CgBlendMode = CgBlendMode(23);

    /// `CoreGraphics.CGBlendMode.destinationAtop`.
    pub const DESTINATION_ATOP: CgBlendMode = CgBlendMode(24);

    /// `CoreGraphics.CGBlendMode.xor`.
    pub const XOR: CgBlendMode = CgBlendMode(25);

    /// `CoreGraphics.CGBlendMode.plusDarker`.
    pub const PLUS_DARKER: CgBlendMode = CgBlendMode(26);

    /// `CoreGraphics.CGBlendMode.plusLighter`.
    pub const PLUS_LIGHTER: CgBlendMode = CgBlendMode(27);
}

/// `CoreGraphics.CGColor`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "CoreGraphics.CGColor"))]
pub struct CgColor {
    pub(crate) absent: Absent,
}

impl Clone for CgColor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgColor {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgColor) -> bool {
        let _ = other;
        match self.absent {}
    }
}
