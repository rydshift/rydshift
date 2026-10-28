// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `CoreGraphics.CGPDFArrayRef`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "CoreGraphics.CGPDFArrayRef")
)]
pub struct CgpdfArrayRef {
    pub(crate) absent: Absent,
}

impl Clone for CgpdfArrayRef {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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

/// `CoreGraphics.CGPDFDictionaryRef`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "CoreGraphics.CGPDFDictionaryRef")
)]
pub struct CgpdfDictionaryRef {
    pub(crate) absent: Absent,
}

impl Clone for CgpdfDictionaryRef {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `CoreGraphics.CGPDFDocument`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "CoreGraphics.CGPDFDocument"))]
pub struct CgpdfDocument {
    pub(crate) absent: Absent,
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

    /// `CoreGraphics.CGPDFDocument.catalog`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "catalog"))]
    pub fn catalog(&self) -> Option<CgpdfDictionaryRef> {
        match self.absent {}
    }

    /// `CoreGraphics.CGPDFDocument.info`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "info"))]
    pub fn info(&self) -> Option<CgpdfDictionaryRef> {
        match self.absent {}
    }

    /// `CoreGraphics.CGPDFDocument.fileIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileIdentifier"))]
    pub fn file_identifier(&self) -> Option<CgpdfArrayRef> {
        match self.absent {}
    }
}

impl CgpdfDocument {
    /// `CoreGraphics.CGPDFDocument.accessPermissions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessPermissions"))]
    pub fn access_permissions(&self) -> CgpdfAccessPermissions {
        match self.absent {}
    }
}

/// `CoreGraphics.CGPDFObjectRef`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "CoreGraphics.CGPDFObjectRef")
)]
pub struct CgpdfObjectRef {
    pub(crate) absent: Absent,
}

impl Clone for CgpdfObjectRef {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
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
