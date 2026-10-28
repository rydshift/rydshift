// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `CoreGraphics.CGMutablePath`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "CoreGraphics.CGMutablePath"))]
pub struct CgMutablePath {
    pub(crate) absent: Absent,
}

impl Clone for CgMutablePath {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgMutablePath {
    /// The value as a `CoreGraphics.CGPath`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_cg_path(&self) -> CgPath {
        match self.absent {}
    }

    /// The value, where `object` is a `CoreGraphics.CGMutablePath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &CgPath) -> Option<CgMutablePath> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgMutablePath) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl CgMutablePath {
    /// `CoreGraphics.CGMutablePath.addRoundedRect(in:cornerWidth:cornerHeight:transform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addRoundedRect(in:cornerWidth:cornerHeight:transform:)")
    )]
    pub fn add_rounded_rect(
        &self,
        rect: CgRect,
        corner_width: f64,
        corner_height: f64,
        transform: CgAffineTransform,
    ) {
        let _ = (rect, corner_width, corner_height, transform);
        match self.absent {}
    }

    /// `CoreGraphics.CGMutablePath.move(to:transform:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "move(to:transform:)"))]
    pub fn move_(&self, point: CgPoint, transform: CgAffineTransform) {
        let _ = (point, transform);
        match self.absent {}
    }

    /// `CoreGraphics.CGMutablePath.addLine(to:transform:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addLine(to:transform:)"))]
    pub fn add_line(&self, point: CgPoint, transform: CgAffineTransform) {
        let _ = (point, transform);
        match self.absent {}
    }

    /// `CoreGraphics.CGMutablePath.addQuadCurve(to:control:transform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addQuadCurve(to:control:transform:)")
    )]
    pub fn add_quad_curve(&self, end: CgPoint, control: CgPoint, transform: CgAffineTransform) {
        let _ = (end, control, transform);
        match self.absent {}
    }

    /// `CoreGraphics.CGMutablePath.addCurve(to:control1:control2:transform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addCurve(to:control1:control2:transform:)")
    )]
    pub fn add_curve(
        &self,
        end: CgPoint,
        control_1: CgPoint,
        control_2: CgPoint,
        transform: CgAffineTransform,
    ) {
        let _ = (end, control_1, control_2, transform);
        match self.absent {}
    }

    /// `CoreGraphics.CGMutablePath.addRect(_:transform:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addRect(_:transform:)"))]
    pub fn add_rect(&self, rect: CgRect, transform: CgAffineTransform) {
        let _ = (rect, transform);
        match self.absent {}
    }

    /// `CoreGraphics.CGMutablePath.addRects(_:transform:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addRects(_:transform:)"))]
    pub fn add_rects(&self, rects: &[CgRect], transform: CgAffineTransform) {
        let _ = (rects, transform);
        match self.absent {}
    }

    /// `CoreGraphics.CGMutablePath.addLines(between:transform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addLines(between:transform:)")
    )]
    pub fn add_lines(&self, points: &[CgPoint], transform: CgAffineTransform) {
        let _ = (points, transform);
        match self.absent {}
    }

    /// `CoreGraphics.CGMutablePath.addEllipse(in:transform:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addEllipse(in:transform:)"))]
    pub fn add_ellipse(&self, rect: CgRect, transform: CgAffineTransform) {
        let _ = (rect, transform);
        match self.absent {}
    }

    /// `CoreGraphics.CGMutablePath.addRelativeArc(center:radius:startAngle:delta:transform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addRelativeArc(center:radius:startAngle:delta:transform:)")
    )]
    pub fn add_relative_arc(
        &self,
        center: CgPoint,
        radius: f64,
        start_angle: f64,
        delta: f64,
        transform: CgAffineTransform,
    ) {
        let _ = (center, radius, start_angle, delta, transform);
        match self.absent {}
    }
}

impl CgMutablePath {
    /// `CoreGraphics.CGMutablePath.addArc(center:radius:startAngle:endAngle:clockwise:transform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "addArc(center:radius:startAngle:endAngle:clockwise:transform:)"
        )
    )]
    pub fn add_arc_center_radius_start_angle_end_angle_clockwise_transform(
        &self,
        center: CgPoint,
        radius: f64,
        start_angle: f64,
        end_angle: f64,
        clockwise: bool,
        transform: CgAffineTransform,
    ) {
        let _ = (center, radius, start_angle, end_angle, clockwise, transform);
        match self.absent {}
    }

    /// `CoreGraphics.CGMutablePath.addArc(tangent1End:tangent2End:radius:transform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addArc(tangent1End:tangent2End:radius:transform:)")
    )]
    pub fn add_arc_tangent1_end_tangent2_end_radius_transform(
        &self,
        tangent_1_end: CgPoint,
        tangent_2_end: CgPoint,
        radius: f64,
        transform: CgAffineTransform,
    ) {
        let _ = (tangent_1_end, tangent_2_end, radius, transform);
        match self.absent {}
    }

    /// `CoreGraphics.CGMutablePath.addPath(_:transform:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addPath(_:transform:)"))]
    pub fn add_path(&self, path: &CgPath, transform: CgAffineTransform) {
        let _ = (path, transform);
        match self.absent {}
    }

    /// `CoreGraphics.CGMutablePath.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> CgMutablePath {
        platform.never()
    }

    /// `CoreGraphics.CGMutablePath.closeSubpath()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "closeSubpath()"))]
    pub fn close_subpath(&self) {
        match self.absent {}
    }
}

/// `CoreGraphics.CGPath`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "CoreGraphics.CGPath"))]
pub struct CgPath {
    pub(crate) absent: Absent,
}

impl Clone for CgPath {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgPath {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgPath) -> bool {
        let _ = other;
        match self.absent {}
    }
}
