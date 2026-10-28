// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `CoreGraphics.CGPDFBox`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "CoreGraphics.CGPDFBox"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgpdfBox(pub i32);

impl CgpdfBox {
    /// `CoreGraphics.CGPDFBox.mediaBox`.
    pub const MEDIA_BOX: CgpdfBox = CgpdfBox(0);

    /// `CoreGraphics.CGPDFBox.cropBox`.
    pub const CROP_BOX: CgpdfBox = CgpdfBox(1);

    /// `CoreGraphics.CGPDFBox.bleedBox`.
    pub const BLEED_BOX: CgpdfBox = CgpdfBox(2);

    /// `CoreGraphics.CGPDFBox.trimBox`.
    pub const TRIM_BOX: CgpdfBox = CgpdfBox(3);

    /// `CoreGraphics.CGPDFBox.artBox`.
    pub const ART_BOX: CgpdfBox = CgpdfBox(4);
}

/// `CoreGraphics.CGPDFDataFormat`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "CoreGraphics.CGPDFDataFormat"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgpdfDataFormat(pub i32);

impl CgpdfDataFormat {
    /// `CoreGraphics.CGPDFDataFormat.raw`.
    pub const RAW: CgpdfDataFormat = CgpdfDataFormat(0);

    /// `CoreGraphics.CGPDFDataFormat.jpegEncoded`.
    pub const JPEG_ENCODED: CgpdfDataFormat = CgpdfDataFormat(1);

    /// `CoreGraphics.CGPDFDataFormat.JPEG2000`.
    pub const JPEG_2000: CgpdfDataFormat = CgpdfDataFormat(2);
}

/// `CoreGraphics.CGPDFDocument`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "CoreGraphics.CGPDFDocument"))]
pub struct CgpdfDocument {
    absent: Absent,
}

impl Clone for CgpdfDocument {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgpdfDocument {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgpdfDocument) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl CgpdfDocument {
    /// `CoreGraphics.CGPDFDocument.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, provider: &CgDataProvider) -> Option<CgpdfDocument> {
        let _ = provider;
        platform.never()
    }

    /// `CoreGraphics.CGPDFDocument.isEncrypted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEncrypted"))]
    pub fn is_encrypted(&self) -> bool {
        match self.absent {}
    }

    /// `CoreGraphics.CGPDFDocument.isUnlocked`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isUnlocked"))]
    pub fn is_unlocked(&self) -> bool {
        match self.absent {}
    }

    /// `CoreGraphics.CGPDFDocument.allowsPrinting`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsPrinting"))]
    pub fn allows_printing(&self) -> bool {
        match self.absent {}
    }

    /// `CoreGraphics.CGPDFDocument.allowsCopying`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsCopying"))]
    pub fn allows_copying(&self) -> bool {
        match self.absent {}
    }

    /// `CoreGraphics.CGPDFDocument.numberOfPages`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfPages"))]
    pub fn number_of_pages(&self) -> isize {
        match self.absent {}
    }

    /// `CoreGraphics.CGPDFDocument.page(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "page(at:)"))]
    pub fn page(&self, page_number: isize) -> Option<CgpdfPage> {
        let _ = page_number;
        match self.absent {}
    }

    /// `CoreGraphics.CGPDFDocument.accessPermissions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessPermissions"))]
    pub fn access_permissions(&self) -> CgpdfAccessPermissions {
        match self.absent {}
    }
}

/// `CoreGraphics.CGPDFObjectType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "CoreGraphics.CGPDFObjectType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgpdfObjectType(pub i32);

impl CgpdfObjectType {
    /// `CoreGraphics.CGPDFObjectType.null`.
    pub const NULL: CgpdfObjectType = CgpdfObjectType(1);

    /// `CoreGraphics.CGPDFObjectType.boolean`.
    pub const BOOLEAN: CgpdfObjectType = CgpdfObjectType(2);

    /// `CoreGraphics.CGPDFObjectType.integer`.
    pub const INTEGER: CgpdfObjectType = CgpdfObjectType(3);

    /// `CoreGraphics.CGPDFObjectType.real`.
    pub const REAL: CgpdfObjectType = CgpdfObjectType(4);

    /// `CoreGraphics.CGPDFObjectType.name`.
    pub const NAME: CgpdfObjectType = CgpdfObjectType(5);

    /// `CoreGraphics.CGPDFObjectType.string`.
    pub const STRING: CgpdfObjectType = CgpdfObjectType(6);

    /// `CoreGraphics.CGPDFObjectType.array`.
    pub const ARRAY: CgpdfObjectType = CgpdfObjectType(7);

    /// `CoreGraphics.CGPDFObjectType.dictionary`.
    pub const DICTIONARY: CgpdfObjectType = CgpdfObjectType(8);

    /// `CoreGraphics.CGPDFObjectType.stream`.
    pub const STREAM: CgpdfObjectType = CgpdfObjectType(9);
}

/// `CoreGraphics.CGPDFPage`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "CoreGraphics.CGPDFPage"))]
pub struct CgpdfPage {
    absent: Absent,
}

impl Clone for CgpdfPage {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgpdfPage {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgpdfPage) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl CgpdfPage {
    /// `CoreGraphics.CGPDFPage.document`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "document"))]
    pub fn document(&self) -> Option<CgpdfDocument> {
        match self.absent {}
    }

    /// `CoreGraphics.CGPDFPage.pageNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pageNumber"))]
    pub fn page_number(&self) -> isize {
        match self.absent {}
    }

    /// `CoreGraphics.CGPDFPage.getBoxRect(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "getBoxRect(_:)"))]
    pub fn get_box_rect(&self, box_: CgpdfBox) -> CgRect {
        let _ = box_;
        match self.absent {}
    }

    /// `CoreGraphics.CGPDFPage.rotationAngle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rotationAngle"))]
    pub fn rotation_angle(&self) -> i32 {
        match self.absent {}
    }

    /// `CoreGraphics.CGPDFPage.getDrawingTransform(_:rect:rotate:preserveAspectRatio:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "getDrawingTransform(_:rect:rotate:preserveAspectRatio:)")
    )]
    pub fn get_drawing_transform(
        &self,
        box_: CgpdfBox,
        rect: CgRect,
        rotate: i32,
        preserve_aspect_ratio: bool,
    ) -> CgAffineTransform {
        let _ = (box_, rect, rotate, preserve_aspect_ratio);
        match self.absent {}
    }
}
