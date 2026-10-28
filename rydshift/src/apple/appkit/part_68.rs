// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsBitmapImageRep {
    /// `AppKit.NSBitmapImageRep.colorAt(x:y:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "colorAt(x:y:)"))]
    pub fn color_at(&self, x: isize, y: isize) -> Option<NsColor> {
        let _ = (x, y);
        match self.absent {}
    }

    /// `AppKit.NSBitmapImageRep.cgImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cgImage"))]
    pub fn cg_image(&self) -> Option<CgImage> {
        match self.absent {}
    }

    /// `AppKit.NSBitmapImageRep.colorSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorSpace"))]
    pub fn color_space(&self) -> NsColorSpace {
        match self.absent {}
    }

    /// `AppKit.NSBitmapImageRep.converting(to:renderingIntent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "converting(to:renderingIntent:)")
    )]
    pub fn converting(
        &self,
        target_space: &NsColorSpace,
        rendering_intent: NsColorRenderingIntent,
    ) -> Option<NsBitmapImageRep> {
        let _ = (target_space, rendering_intent);
        match self.absent {}
    }

    /// `AppKit.NSBitmapImageRep.retagging(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "retagging(with:)"))]
    pub fn retagging(&self, new_space: &NsColorSpace) -> Option<NsBitmapImageRep> {
        let _ = new_space;
        match self.absent {}
    }

    /// `AppKit.NSBitmapImageRep.setProperty(_:withValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setProperty(_:withValue:)"))]
    pub fn set_property(&self, property: &NsBitmapImageRepPropertyKey, value: Option<&NsObject>) {
        let _ = (property, value);
        match self.absent {}
    }

    /// `AppKit.NSBitmapImageRep.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsBitmapImageRep {
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsBitmapImageRep> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSBitmapImageRep.FileType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSBitmapImageRep.FileType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsBitmapImageRepFileType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tiff"))]
    Tiff,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bmp"))]
    Bmp,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "gif"))]
    Gif,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "jpeg"))]
    Jpeg,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "png"))]
    Png,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "jpeg2000"))]
    Jpeg2000,
}

/// `AppKit.NSBitmapImageRep.Format`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSBitmapImageRep.Format")
)]
pub struct NsBitmapImageRepFormat {
    pub(crate) absent: Absent,
}

impl Clone for NsBitmapImageRepFormat {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsBitmapImageRepFormat {
    /// `AppKit.NSBitmapImageRep.Format.alphaFirst`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alphaFirst"))]
    pub fn alpha_first(platform: Platform) -> NsBitmapImageRepFormat {
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.Format.alphaNonpremultiplied`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alphaNonpremultiplied")
    )]
    pub fn alpha_nonpremultiplied(platform: Platform) -> NsBitmapImageRepFormat {
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.Format.floatingPointSamples`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "floatingPointSamples")
    )]
    pub fn floating_point_samples(platform: Platform) -> NsBitmapImageRepFormat {
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.Format.sixteenBitLittleEndian`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sixteenBitLittleEndian")
    )]
    pub fn sixteen_bit_little_endian(platform: Platform) -> NsBitmapImageRepFormat {
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.Format.thirtyTwoBitLittleEndian`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "thirtyTwoBitLittleEndian")
    )]
    pub fn thirty_two_bit_little_endian(platform: Platform) -> NsBitmapImageRepFormat {
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.Format.sixteenBitBigEndian`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sixteenBitBigEndian")
    )]
    pub fn sixteen_bit_big_endian(platform: Platform) -> NsBitmapImageRepFormat {
        platform.never()
    }

    /// `AppKit.NSBitmapImageRep.Format.thirtyTwoBitBigEndian`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "thirtyTwoBitBigEndian")
    )]
    pub fn thirty_two_bit_big_endian(platform: Platform) -> NsBitmapImageRepFormat {
        platform.never()
    }
}

/// `AppKit.NSBitmapImageRep.LoadStatus`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSBitmapImageRep.LoadStatus")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsBitmapImageRepLoadStatus {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unknownType"))]
    UnknownType,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "readingHeader"))]
    ReadingHeader,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "willNeedAllData"))]
    WillNeedAllData,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "invalidData"))]
    InvalidData,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unexpectedEOF"))]
    UnexpectedEof,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "completed"))]
    Completed,
}

/// `AppKit.NSBitmapImageRep.PropertyKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSBitmapImageRep.PropertyKey")
)]
pub struct NsBitmapImageRepPropertyKey {
    pub(crate) absent: Absent,
}

impl Clone for NsBitmapImageRepPropertyKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
