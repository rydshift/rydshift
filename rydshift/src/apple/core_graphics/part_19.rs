// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CgPathElementType {
    /// `CoreGraphics.CGPathElementType.moveToPoint`.
    pub const MOVE_TO_POINT: CgPathElementType = CgPathElementType(0);

    /// `CoreGraphics.CGPathElementType.addLineToPoint`.
    pub const ADD_LINE_TO_POINT: CgPathElementType = CgPathElementType(1);

    /// `CoreGraphics.CGPathElementType.addQuadCurveToPoint`.
    pub const ADD_QUAD_CURVE_TO_POINT: CgPathElementType = CgPathElementType(2);

    /// `CoreGraphics.CGPathElementType.addCurveToPoint`.
    pub const ADD_CURVE_TO_POINT: CgPathElementType = CgPathElementType(3);

    /// `CoreGraphics.CGPathElementType.closeSubpath`.
    pub const CLOSE_SUBPATH: CgPathElementType = CgPathElementType(4);
}

/// `CoreGraphics.CGPathFillRule`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "CoreGraphics.CGPathFillRule"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CgPathFillRule {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "winding"))]
    Winding,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "evenOdd"))]
    EvenOdd,
}

/// `CoreGraphics.CGPattern`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "CoreGraphics.CGPattern"))]
pub struct CgPattern {
    pub(crate) absent: Absent,
}

impl Clone for CgPattern {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgPattern {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgPattern) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `CoreGraphics.CGPatternCallbacks`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "CoreGraphics.CGPatternCallbacks")
)]
pub struct CgPatternCallbacks {
    pub(crate) absent: Absent,
}

impl Clone for CgPatternCallbacks {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgPatternCallbacks {
    /// `CoreGraphics.CGPatternCallbacks.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> CgPatternCallbacks {
        platform.never()
    }

    /// `CoreGraphics.CGPatternCallbacks.version`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "version"))]
    pub fn version(&self) -> u32 {
        match self.absent {}
    }

    /// Sets `CoreGraphics.CGPatternCallbacks.version`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "version", set))]
    pub fn set_version(&mut self, value: u32) {
        let _ = value;
        match self.absent {}
    }
}

/// `CoreGraphics.CGPatternTiling`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "CoreGraphics.CGPatternTiling"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgPatternTiling(pub i32);

impl CgPatternTiling {
    /// `CoreGraphics.CGPatternTiling.noDistortion`.
    pub const NO_DISTORTION: CgPatternTiling = CgPatternTiling(0);

    /// `CoreGraphics.CGPatternTiling.constantSpacingMinimalDistortion`.
    pub const CONSTANT_SPACING_MINIMAL_DISTORTION: CgPatternTiling = CgPatternTiling(1);

    /// `CoreGraphics.CGPatternTiling.constantSpacing`.
    pub const CONSTANT_SPACING: CgPatternTiling = CgPatternTiling(2);
}

/// `CoreFoundation.CGPoint`.
#[cfg_attr(rydshift, rydshift_tool::apple(record = "CoreFoundation.CGPoint"))]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CgPoint {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "x"))]
    pub x: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "y"))]
    pub y: f64,
}

impl CgPoint {
    /// `CoreFoundation.CGPoint.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> CgPoint {
        platform.never()
    }

    /// `CoreFoundation.CGPoint.zero`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "zero", module = "CoreGraphics")
    )]
    pub fn zero(platform: Platform) -> CgPoint {
        platform.never()
    }

    /// `CoreFoundation.CGPoint.init(x:y:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(x:y:)", module = "CoreGraphics")
    )]
    pub fn with_x_y_isize_isize(platform: Platform, x: isize, y: isize) -> CgPoint {
        let _ = (x, y);
        platform.never()
    }

    /// `CoreFoundation.CGPoint.debugDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "debugDescription", module = "CoreGraphics")
    )]
    pub fn debug_description(&self, platform: Platform) -> String {
        platform.never()
    }

    /// `CoreFoundation.CGPoint.hashValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hashValue", module = "CoreGraphics")
    )]
    pub fn hash_value(&self, platform: Platform) -> isize {
        platform.never()
    }

    /// `CoreFoundation.CGPoint.applying(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "applying(_:)", module = "CoreGraphics")
    )]
    pub fn applying_cg_affine_transform(
        &self,
        platform: Platform,
        t: CgAffineTransform,
    ) -> CgPoint {
        let _ = t;
        platform.never()
    }

    /// `CoreFoundation.CGPoint.equalTo(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "equalTo(_:)", module = "CoreGraphics")
    )]
    pub fn equal_to(&self, platform: Platform, point_2: CgPoint) -> bool {
        let _ = point_2;
        platform.never()
    }
}

/// `CoreFoundation.CGRect`.
#[cfg_attr(rydshift, rydshift_tool::apple(record = "CoreFoundation.CGRect"))]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CgRect {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "origin"))]
    pub origin: CgPoint,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "size"))]
    pub size: CgSize,
}
