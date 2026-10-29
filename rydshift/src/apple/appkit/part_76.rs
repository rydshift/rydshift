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
    rydshift_tool::apple(raw = "AppKit.NSBitmapImageRep.FileType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsBitmapImageRepFileType(pub usize);

impl NsBitmapImageRepFileType {
    /// `AppKit.NSBitmapImageRep.FileType.tiff`.
    pub const TIFF: NsBitmapImageRepFileType = NsBitmapImageRepFileType(0);

    /// `AppKit.NSBitmapImageRep.FileType.bmp`.
    pub const BMP: NsBitmapImageRepFileType = NsBitmapImageRepFileType(1);

    /// `AppKit.NSBitmapImageRep.FileType.gif`.
    pub const GIF: NsBitmapImageRepFileType = NsBitmapImageRepFileType(2);

    /// `AppKit.NSBitmapImageRep.FileType.jpeg`.
    pub const JPEG: NsBitmapImageRepFileType = NsBitmapImageRepFileType(3);

    /// `AppKit.NSBitmapImageRep.FileType.png`.
    pub const PNG: NsBitmapImageRepFileType = NsBitmapImageRepFileType(4);

    /// `AppKit.NSBitmapImageRep.FileType.jpeg2000`.
    pub const JPEG_2000: NsBitmapImageRepFileType = NsBitmapImageRepFileType(5);
}

/// `AppKit.NSBitmapImageRep.Format`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSBitmapImageRep.Format", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsBitmapImageRepFormat(pub usize);

impl std::ops::BitOr for NsBitmapImageRepFormat {
    type Output = NsBitmapImageRepFormat;

    fn bitor(self, other: NsBitmapImageRepFormat) -> NsBitmapImageRepFormat {
        NsBitmapImageRepFormat(self.0 | other.0)
    }
}

impl NsBitmapImageRepFormat {
    /// `AppKit.NSBitmapImageRep.Format.alphaFirst`.
    pub const ALPHA_FIRST: NsBitmapImageRepFormat = NsBitmapImageRepFormat(1);

    /// `AppKit.NSBitmapImageRep.Format.alphaNonpremultiplied`.
    pub const ALPHA_NONPREMULTIPLIED: NsBitmapImageRepFormat = NsBitmapImageRepFormat(2);

    /// `AppKit.NSBitmapImageRep.Format.floatingPointSamples`.
    pub const FLOATING_POINT_SAMPLES: NsBitmapImageRepFormat = NsBitmapImageRepFormat(4);

    /// `AppKit.NSBitmapImageRep.Format.sixteenBitLittleEndian`.
    pub const SIXTEEN_BIT_LITTLE_ENDIAN: NsBitmapImageRepFormat = NsBitmapImageRepFormat(256);

    /// `AppKit.NSBitmapImageRep.Format.thirtyTwoBitLittleEndian`.
    pub const THIRTY_TWO_BIT_LITTLE_ENDIAN: NsBitmapImageRepFormat = NsBitmapImageRepFormat(512);

    /// `AppKit.NSBitmapImageRep.Format.sixteenBitBigEndian`.
    pub const SIXTEEN_BIT_BIG_ENDIAN: NsBitmapImageRepFormat = NsBitmapImageRepFormat(1024);

    /// `AppKit.NSBitmapImageRep.Format.thirtyTwoBitBigEndian`.
    pub const THIRTY_TWO_BIT_BIG_ENDIAN: NsBitmapImageRepFormat = NsBitmapImageRepFormat(2048);
}

/// `AppKit.NSBitmapImageRep.LoadStatus`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSBitmapImageRep.LoadStatus")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsBitmapImageRepLoadStatus(pub isize);

impl NsBitmapImageRepLoadStatus {
    /// `AppKit.NSBitmapImageRep.LoadStatus.unknownType`.
    pub const UNKNOWN_TYPE: NsBitmapImageRepLoadStatus = NsBitmapImageRepLoadStatus(-1);

    /// `AppKit.NSBitmapImageRep.LoadStatus.readingHeader`.
    pub const READING_HEADER: NsBitmapImageRepLoadStatus = NsBitmapImageRepLoadStatus(-2);

    /// `AppKit.NSBitmapImageRep.LoadStatus.willNeedAllData`.
    pub const WILL_NEED_ALL_DATA: NsBitmapImageRepLoadStatus = NsBitmapImageRepLoadStatus(-3);

    /// `AppKit.NSBitmapImageRep.LoadStatus.invalidData`.
    pub const INVALID_DATA: NsBitmapImageRepLoadStatus = NsBitmapImageRepLoadStatus(-4);

    /// `AppKit.NSBitmapImageRep.LoadStatus.unexpectedEOF`.
    pub const UNEXPECTED_EOF: NsBitmapImageRepLoadStatus = NsBitmapImageRepLoadStatus(-5);

    /// `AppKit.NSBitmapImageRep.LoadStatus.completed`.
    pub const COMPLETED: NsBitmapImageRepLoadStatus = NsBitmapImageRepLoadStatus(-6);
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
