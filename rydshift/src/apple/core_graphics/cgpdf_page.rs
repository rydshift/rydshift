// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `CoreGraphics.CGPDFPage`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "CoreGraphics.CGPDFPage"))]
pub struct CgpdfPage {
    pub(crate) absent: Absent,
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

    /// `CoreGraphics.CGPDFPage.dictionary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dictionary"))]
    pub fn dictionary(&self) -> Option<CgpdfDictionaryRef> {
        match self.absent {}
    }
}

/// `CoreGraphics.CGPDFStreamRef`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "CoreGraphics.CGPDFStreamRef")
)]
pub struct CgpdfStreamRef {
    pub(crate) absent: Absent,
}

impl Clone for CgpdfStreamRef {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `CoreGraphics.CGPDFStringRef`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "CoreGraphics.CGPDFStringRef")
)]
pub struct CgpdfStringRef {
    pub(crate) absent: Absent,
}

impl Clone for CgpdfStringRef {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `CoreGraphics.CGPDFTagProperty`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "CoreGraphics.CGPDFTagProperty")
)]
pub struct CgpdfTagProperty {
    pub(crate) absent: Absent,
}

impl Clone for CgpdfTagProperty {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgpdfTagProperty {
    /// `CoreGraphics.CGPDFTagProperty.actualText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "actualText"))]
    pub fn actual_text(platform: Platform) -> CgpdfTagProperty {
        platform.never()
    }

    /// `CoreGraphics.CGPDFTagProperty.alternativeText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alternativeText"))]
    pub fn alternative_text(platform: Platform) -> CgpdfTagProperty {
        platform.never()
    }

    /// `CoreGraphics.CGPDFTagProperty.titleText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "titleText"))]
    pub fn title_text(platform: Platform) -> CgpdfTagProperty {
        platform.never()
    }

    /// `CoreGraphics.CGPDFTagProperty.languageText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "languageText"))]
    pub fn language_text(platform: Platform) -> CgpdfTagProperty {
        platform.never()
    }
}

/// `CoreGraphics.CGPDFTagType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "CoreGraphics.CGPDFTagType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgpdfTagType(pub i32);
