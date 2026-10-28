// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CgSize {
    /// `CoreFoundation.CGSize.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> CgSize {
        platform.never()
    }

    /// `CoreFoundation.CGSize.zero`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "zero", module = "CoreGraphics")
    )]
    pub fn zero(platform: Platform) -> CgSize {
        platform.never()
    }

    /// `CoreFoundation.CGSize.init(width:height:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(width:height:)", module = "CoreGraphics")
    )]
    pub fn with_width_height_isize_isize(
        platform: Platform,
        width: isize,
        height: isize,
    ) -> CgSize {
        let _ = (width, height);
        platform.never()
    }

    /// `CoreFoundation.CGSize.debugDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "debugDescription", module = "CoreGraphics")
    )]
    pub fn debug_description(&self, platform: Platform) -> String {
        platform.never()
    }

    /// `CoreFoundation.CGSize.hashValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hashValue", module = "CoreGraphics")
    )]
    pub fn hash_value(&self, platform: Platform) -> isize {
        platform.never()
    }

    /// `CoreFoundation.CGSize.applying(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "applying(_:)", module = "CoreGraphics")
    )]
    pub fn applying(&self, platform: Platform, t: CgAffineTransform) -> CgSize {
        let _ = t;
        platform.never()
    }

    /// `CoreFoundation.CGSize.equalTo(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "equalTo(_:)", module = "CoreGraphics")
    )]
    pub fn equal_to(&self, platform: Platform, size_2: CgSize) -> bool {
        let _ = size_2;
        platform.never()
    }
}

/// `CoreGraphics.CGTextDrawingMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "CoreGraphics.CGTextDrawingMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgTextDrawingMode(pub i32);

impl CgTextDrawingMode {
    /// `CoreGraphics.CGTextDrawingMode.fill`.
    pub const FILL: CgTextDrawingMode = CgTextDrawingMode(0);

    /// `CoreGraphics.CGTextDrawingMode.stroke`.
    pub const STROKE: CgTextDrawingMode = CgTextDrawingMode(1);

    /// `CoreGraphics.CGTextDrawingMode.fillStroke`.
    pub const FILL_STROKE: CgTextDrawingMode = CgTextDrawingMode(2);

    /// `CoreGraphics.CGTextDrawingMode.invisible`.
    pub const INVISIBLE: CgTextDrawingMode = CgTextDrawingMode(3);

    /// `CoreGraphics.CGTextDrawingMode.fillClip`.
    pub const FILL_CLIP: CgTextDrawingMode = CgTextDrawingMode(4);

    /// `CoreGraphics.CGTextDrawingMode.strokeClip`.
    pub const STROKE_CLIP: CgTextDrawingMode = CgTextDrawingMode(5);

    /// `CoreGraphics.CGTextDrawingMode.fillStrokeClip`.
    pub const FILL_STROKE_CLIP: CgTextDrawingMode = CgTextDrawingMode(6);

    /// `CoreGraphics.CGTextDrawingMode.clip`.
    pub const CLIP: CgTextDrawingMode = CgTextDrawingMode(7);
}

/// `CoreGraphics.CGToneMapping`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "CoreGraphics.CGToneMapping"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgToneMapping(pub u32);

impl CgToneMapping {
    /// `CoreGraphics.CGToneMapping.default`.
    pub const DEFAULT: CgToneMapping = CgToneMapping(0);

    /// `CoreGraphics.CGToneMapping.imageSpecificLumaScaling`.
    pub const IMAGE_SPECIFIC_LUMA_SCALING: CgToneMapping = CgToneMapping(1);

    /// `CoreGraphics.CGToneMapping.referenceWhiteBased`.
    pub const REFERENCE_WHITE_BASED: CgToneMapping = CgToneMapping(2);

    /// `CoreGraphics.CGToneMapping.ituRecommended`.
    pub const ITU_RECOMMENDED: CgToneMapping = CgToneMapping(3);

    /// `CoreGraphics.CGToneMapping.exrGamma`.
    pub const EXR_GAMMA: CgToneMapping = CgToneMapping(4);

    /// `CoreGraphics.CGToneMapping.none`.
    pub const NONE: CgToneMapping = CgToneMapping(5);
}

/// `CoreFoundation.CGVector`.
#[cfg_attr(rydshift, rydshift_tool::apple(record = "CoreFoundation.CGVector"))]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CgVector {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "dx"))]
    pub dx: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "dy"))]
    pub dy: f64,
}

impl CgVector {
    /// `CoreFoundation.CGVector.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> CgVector {
        platform.never()
    }

    /// `CoreFoundation.CGVector.zero`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "zero", module = "CoreGraphics")
    )]
    pub fn zero(platform: Platform) -> CgVector {
        platform.never()
    }

    /// `CoreFoundation.CGVector.init(dx:dy:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(dx:dy:)", module = "CoreGraphics")
    )]
    pub fn with_dx_dy_isize_isize(platform: Platform, dx: isize, dy: isize) -> CgVector {
        let _ = (dx, dy);
        platform.never()
    }

    /// `CoreFoundation.CGVector.hashValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hashValue", module = "CoreGraphics")
    )]
    pub fn hash_value(&self, platform: Platform) -> isize {
        platform.never()
    }

    /// `CoreFoundation.CGVector.debugDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "debugDescription", module = "CoreGraphics")
    )]
    pub fn debug_description(&self, platform: Platform) -> String {
        platform.never()
    }
}

/// `CoreGraphics.CGPDFAccessPermissions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "CoreGraphics.CGPDFAccessPermissions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgpdfAccessPermissions(pub u32);

impl std::ops::BitOr for CgpdfAccessPermissions {
    type Output = CgpdfAccessPermissions;

    fn bitor(self, other: CgpdfAccessPermissions) -> CgpdfAccessPermissions {
        CgpdfAccessPermissions(self.0 | other.0)
    }
}

impl CgpdfAccessPermissions {
    /// `CoreGraphics.CGPDFAccessPermissions.allowsLowQualityPrinting`.
    pub const ALLOWS_LOW_QUALITY_PRINTING: CgpdfAccessPermissions = CgpdfAccessPermissions(1);

    /// `CoreGraphics.CGPDFAccessPermissions.allowsHighQualityPrinting`.
    pub const ALLOWS_HIGH_QUALITY_PRINTING: CgpdfAccessPermissions = CgpdfAccessPermissions(2);

    /// `CoreGraphics.CGPDFAccessPermissions.allowsDocumentChanges`.
    pub const ALLOWS_DOCUMENT_CHANGES: CgpdfAccessPermissions = CgpdfAccessPermissions(4);

    /// `CoreGraphics.CGPDFAccessPermissions.allowsDocumentAssembly`.
    pub const ALLOWS_DOCUMENT_ASSEMBLY: CgpdfAccessPermissions = CgpdfAccessPermissions(8);

    /// `CoreGraphics.CGPDFAccessPermissions.allowsContentCopying`.
    pub const ALLOWS_CONTENT_COPYING: CgpdfAccessPermissions = CgpdfAccessPermissions(16);

    /// `CoreGraphics.CGPDFAccessPermissions.allowsContentAccessibility`.
    pub const ALLOWS_CONTENT_ACCESSIBILITY: CgpdfAccessPermissions = CgpdfAccessPermissions(32);

    /// `CoreGraphics.CGPDFAccessPermissions.allowsCommenting`.
    pub const ALLOWS_COMMENTING: CgpdfAccessPermissions = CgpdfAccessPermissions(64);

    /// `CoreGraphics.CGPDFAccessPermissions.allowsFormFieldEntry`.
    pub const ALLOWS_FORM_FIELD_ENTRY: CgpdfAccessPermissions = CgpdfAccessPermissions(128);
}
