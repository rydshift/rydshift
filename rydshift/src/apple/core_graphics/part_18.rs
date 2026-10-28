// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CgPath {
    /// `CoreGraphics.CGPath.copy(strokingWithWidth:lineCap:lineJoin:miterLimit:transform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "copy(strokingWithWidth:lineCap:lineJoin:miterLimit:transform:)"
        )
    )]
    pub fn copy_stroking_with_width_line_cap_line_join_miter_limit_transform(
        &self,
        line_width: f64,
        line_cap: CgLineCap,
        line_join: CgLineJoin,
        miter_limit: f64,
        transform: CgAffineTransform,
    ) -> CgPath {
        let _ = (line_width, line_cap, line_join, miter_limit, transform);
        match self.absent {}
    }

    /// `CoreGraphics.CGPath.contains(_:using:transform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "contains(_:using:transform:)")
    )]
    pub fn contains(
        &self,
        point: CgPoint,
        rule: CgPathFillRule,
        transform: CgAffineTransform,
    ) -> bool {
        let _ = (point, rule, transform);
        match self.absent {}
    }

    /// `CoreGraphics.CGPath.union(_:using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "union(_:using:)"))]
    pub fn union_(&self, other: &CgPath, rule: CgPathFillRule) -> CgPath {
        let _ = (other, rule);
        match self.absent {}
    }

    /// `CoreGraphics.CGPath.intersection(_:using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersection(_:using:)"))]
    pub fn intersection(&self, other: &CgPath, rule: CgPathFillRule) -> CgPath {
        let _ = (other, rule);
        match self.absent {}
    }

    /// `CoreGraphics.CGPath.subtracting(_:using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "subtracting(_:using:)"))]
    pub fn subtracting(&self, other: &CgPath, rule: CgPathFillRule) -> CgPath {
        let _ = (other, rule);
        match self.absent {}
    }

    /// `CoreGraphics.CGPath.symmetricDifference(_:using:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "symmetricDifference(_:using:)")
    )]
    pub fn symmetric_difference(&self, other: &CgPath, rule: CgPathFillRule) -> CgPath {
        let _ = (other, rule);
        match self.absent {}
    }

    /// `CoreGraphics.CGPath.lineSubtracting(_:using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lineSubtracting(_:using:)"))]
    pub fn line_subtracting(&self, other: &CgPath, rule: CgPathFillRule) -> CgPath {
        let _ = (other, rule);
        match self.absent {}
    }

    /// `CoreGraphics.CGPath.lineIntersection(_:using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lineIntersection(_:using:)"))]
    pub fn line_intersection(&self, other: &CgPath, rule: CgPathFillRule) -> CgPath {
        let _ = (other, rule);
        match self.absent {}
    }

    /// `CoreGraphics.CGPath.normalized(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "normalized(using:)"))]
    pub fn normalized(&self, rule: CgPathFillRule) -> CgPath {
        let _ = rule;
        match self.absent {}
    }

    /// `CoreGraphics.CGPath.flattened(threshold:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "flattened(threshold:)"))]
    pub fn flattened(&self, threshold: f64) -> CgPath {
        let _ = threshold;
        match self.absent {}
    }
}

impl CgPath {
    /// `CoreGraphics.CGPath.intersects(_:using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersects(_:using:)"))]
    pub fn intersects(&self, other: &CgPath, rule: CgPathFillRule) -> bool {
        let _ = (other, rule);
        match self.absent {}
    }

    /// `CoreGraphics.CGPath.componentsSeparated(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "componentsSeparated(using:)"))]
    pub fn components_separated(&self, rule: CgPathFillRule) -> Vec<CgPath> {
        let _ = rule;
        match self.absent {}
    }

    /// `CoreGraphics.CGPath.copy()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "copy()"))]
    pub fn copy(&self) -> Option<CgPath> {
        match self.absent {}
    }

    /// `CoreGraphics.CGPath.mutableCopy()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mutableCopy()"))]
    pub fn mutable_copy(&self) -> Option<CgMutablePath> {
        match self.absent {}
    }

    /// `CoreGraphics.CGPath.isEmpty`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEmpty"))]
    pub fn is_empty(&self) -> bool {
        match self.absent {}
    }

    /// `CoreGraphics.CGPath.currentPoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentPoint"))]
    pub fn current_point(&self) -> CgPoint {
        match self.absent {}
    }

    /// `CoreGraphics.CGPath.boundingBox`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "boundingBox"))]
    pub fn bounding_box(&self) -> CgRect {
        match self.absent {}
    }

    /// `CoreGraphics.CGPath.boundingBoxOfPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "boundingBoxOfPath"))]
    pub fn bounding_box_of_path(&self) -> CgRect {
        match self.absent {}
    }
}

/// `CoreGraphics.CGPathDrawingMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "CoreGraphics.CGPathDrawingMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgPathDrawingMode(pub i32);

impl CgPathDrawingMode {
    /// `CoreGraphics.CGPathDrawingMode.fill`.
    pub const FILL: CgPathDrawingMode = CgPathDrawingMode(0);

    /// `CoreGraphics.CGPathDrawingMode.eoFill`.
    pub const EO_FILL: CgPathDrawingMode = CgPathDrawingMode(1);

    /// `CoreGraphics.CGPathDrawingMode.stroke`.
    pub const STROKE: CgPathDrawingMode = CgPathDrawingMode(2);

    /// `CoreGraphics.CGPathDrawingMode.fillStroke`.
    pub const FILL_STROKE: CgPathDrawingMode = CgPathDrawingMode(3);

    /// `CoreGraphics.CGPathDrawingMode.eoFillStroke`.
    pub const EO_FILL_STROKE: CgPathDrawingMode = CgPathDrawingMode(4);
}

/// `CoreGraphics.CGPathElement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "CoreGraphics.CGPathElement")
)]
pub struct CgPathElement {
    pub(crate) absent: Absent,
}

impl Clone for CgPathElement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgPathElement {
    /// `CoreGraphics.CGPathElement.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "type"))]
    pub fn type_(&self) -> CgPathElementType {
        match self.absent {}
    }

    /// Sets `CoreGraphics.CGPathElement.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "type", set))]
    pub fn set_type(&mut self, value: CgPathElementType) {
        let _ = value;
        match self.absent {}
    }
}

/// `CoreGraphics.CGPathElementType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "CoreGraphics.CGPathElementType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgPathElementType(pub i32);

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
