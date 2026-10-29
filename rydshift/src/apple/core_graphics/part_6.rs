// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CgContext {
    /// `CoreGraphics.CGContext.scaleBy(x:y:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scaleBy(x:y:)"))]
    pub fn scale_by(&self, sx: f64, sy: f64) {
        let _ = (sx, sy);
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.translateBy(x:y:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "translateBy(x:y:)"))]
    pub fn translate_by(&self, tx: f64, ty: f64) {
        let _ = (tx, ty);
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.rotate(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rotate(by:)"))]
    pub fn rotate(&self, angle: f64) {
        let _ = angle;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.concatenate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "concatenate(_:)"))]
    pub fn concatenate(&self, transform: CgAffineTransform) {
        let _ = transform;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.ctm`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ctm"))]
    pub fn ctm(&self) -> CgAffineTransform {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setLineWidth(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setLineWidth(_:)"))]
    pub fn set_line_width(&self, width: f64) {
        let _ = width;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setLineCap(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setLineCap(_:)"))]
    pub fn set_line_cap(&self, cap: CgLineCap) {
        let _ = cap;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setLineJoin(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setLineJoin(_:)"))]
    pub fn set_line_join(&self, join: CgLineJoin) {
        let _ = join;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setMiterLimit(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setMiterLimit(_:)"))]
    pub fn set_miter_limit(&self, limit: f64) {
        let _ = limit;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setFlatness(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setFlatness(_:)"))]
    pub fn set_flatness(&self, flatness: f64) {
        let _ = flatness;
        match self.absent {}
    }
}

impl CgContext {
    /// `CoreGraphics.CGContext.setAlpha(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAlpha(_:)"))]
    pub fn set_alpha(&self, alpha: f64) {
        let _ = alpha;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setBlendMode(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setBlendMode(_:)"))]
    pub fn set_blend_mode(&self, mode: CgBlendMode) {
        let _ = mode;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.beginPath()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginPath()"))]
    pub fn begin_path(&self) {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.closePath()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "closePath()"))]
    pub fn close_path(&self) {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.addRect(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addRect(_:)"))]
    pub fn add_rect(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.addEllipse(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addEllipse(in:)"))]
    pub fn add_ellipse(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.addPath(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addPath(_:)"))]
    pub fn add_path(&self, path: &CgPath) {
        let _ = path;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.replacePathWithStrokedPath()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "replacePathWithStrokedPath()")
    )]
    pub fn replace_path_with_stroked_path(&self) {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.isPathEmpty`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPathEmpty"))]
    pub fn is_path_empty(&self) -> bool {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.currentPointOfPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentPointOfPath"))]
    pub fn current_point_of_path(&self) -> CgPoint {
        match self.absent {}
    }
}

impl CgContext {
    /// `CoreGraphics.CGContext.boundingBoxOfPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "boundingBoxOfPath"))]
    pub fn bounding_box_of_path(&self) -> CgRect {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.path`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "path"))]
    pub fn path(&self) -> Option<CgPath> {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.pathContains(_:mode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pathContains(_:mode:)"))]
    pub fn path_contains(&self, point: CgPoint, mode: CgPathDrawingMode) -> bool {
        let _ = (point, mode);
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.drawPath(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawPath(using:)"))]
    pub fn draw_path(&self, mode: CgPathDrawingMode) {
        let _ = mode;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.strokePath()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "strokePath()"))]
    pub fn stroke_path(&self) {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.stroke(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stroke(_:)"))]
    pub fn stroke(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.stroke(_:width:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stroke(_:width:)"))]
    pub fn stroke_width(&self, rect: CgRect, width: f64) {
        let _ = (rect, width);
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.clear(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "clear(_:)"))]
    pub fn clear(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.fillEllipse(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fillEllipse(in:)"))]
    pub fn fill_ellipse(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.strokeEllipse(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "strokeEllipse(in:)"))]
    pub fn stroke_ellipse(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }
}
