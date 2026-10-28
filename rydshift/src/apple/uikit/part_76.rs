// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiBezierPath {
    /// `UIKit.UIBezierPath.move(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "move(to:)"))]
    pub fn move_(&self, point: CgPoint) {
        let _ = point;
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.addLine(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addLine(to:)"))]
    pub fn add_line(&self, point: CgPoint) {
        let _ = point;
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.addCurve(to:controlPoint1:controlPoint2:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addCurve(to:controlPoint1:controlPoint2:)")
    )]
    pub fn add_curve(
        &self,
        end_point: CgPoint,
        control_point_1: CgPoint,
        control_point_2: CgPoint,
    ) {
        let _ = (end_point, control_point_1, control_point_2);
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.addQuadCurve(to:controlPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addQuadCurve(to:controlPoint:)")
    )]
    pub fn add_quad_curve(&self, end_point: CgPoint, control_point: CgPoint) {
        let _ = (end_point, control_point);
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.addArc(withCenter:radius:startAngle:endAngle:clockwise:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addArc(withCenter:radius:startAngle:endAngle:clockwise:)")
    )]
    pub fn add_arc(
        &self,
        center: CgPoint,
        radius: f64,
        start_angle: f64,
        end_angle: f64,
        clockwise: bool,
    ) {
        let _ = (center, radius, start_angle, end_angle, clockwise);
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.close()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "close()"))]
    pub fn close(&self) {
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.removeAllPoints()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllPoints()"))]
    pub fn remove_all_points(&self) {
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.append(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "append(_:)"))]
    pub fn append(&self, bezier_path: &UiBezierPath) {
        let _ = bezier_path;
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.reversing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reversing()"))]
    pub fn reversing(&self) -> UiBezierPath {
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.apply(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "apply(_:)"))]
    pub fn apply(&self, transform: CgAffineTransform) {
        let _ = transform;
        match self.absent {}
    }
}

impl UiBezierPath {
    /// `UIKit.UIBezierPath.isEmpty`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEmpty"))]
    pub fn is_empty(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds"))]
    pub fn bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.currentPoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentPoint"))]
    pub fn current_point(&self) -> CgPoint {
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, point: CgPoint) -> bool {
        let _ = point;
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.lineWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineWidth"))]
    pub fn line_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIBezierPath.lineWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineWidth", set))]
    pub fn set_line_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.lineCapStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineCapStyle"))]
    pub fn line_cap_style(&self) -> CgLineCap {
        match self.absent {}
    }

    /// Sets `UIKit.UIBezierPath.lineCapStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineCapStyle", set))]
    pub fn set_line_cap_style(&self, value: CgLineCap) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.lineJoinStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineJoinStyle"))]
    pub fn line_join_style(&self) -> CgLineJoin {
        match self.absent {}
    }

    /// Sets `UIKit.UIBezierPath.lineJoinStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineJoinStyle", set))]
    pub fn set_line_join_style(&self, value: CgLineJoin) {
        let _ = value;
        match self.absent {}
    }
}

impl UiBezierPath {
    /// `UIKit.UIBezierPath.miterLimit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "miterLimit"))]
    pub fn miter_limit(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIBezierPath.miterLimit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "miterLimit", set))]
    pub fn set_miter_limit(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.flatness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "flatness"))]
    pub fn flatness(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIBezierPath.flatness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "flatness", set))]
    pub fn set_flatness(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.usesEvenOddFillRule`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesEvenOddFillRule"))]
    pub fn uses_even_odd_fill_rule(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIBezierPath.usesEvenOddFillRule`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesEvenOddFillRule", set))]
    pub fn set_uses_even_odd_fill_rule(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.fill()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fill()"))]
    pub fn fill(&self) {
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.stroke()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stroke()"))]
    pub fn stroke(&self) {
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.fill(with:alpha:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fill(with:alpha:)"))]
    pub fn fill_with_alpha(&self, blend_mode: CgBlendMode, alpha: f64) {
        let _ = (blend_mode, alpha);
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.stroke(with:alpha:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stroke(with:alpha:)"))]
    pub fn stroke_with_alpha(&self, blend_mode: CgBlendMode, alpha: f64) {
        let _ = (blend_mode, alpha);
        match self.absent {}
    }
}
