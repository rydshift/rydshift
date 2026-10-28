// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsBezierPath {
    /// `AppKit.NSBezierPath.relativeCurve(to:controlPoint1:controlPoint2:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "relativeCurve(to:controlPoint1:controlPoint2:)")
    )]
    pub fn relative_curve_to_control_point1_control_point2(
        &self,
        end_point: CgPoint,
        control_point_1: CgPoint,
        control_point_2: CgPoint,
    ) {
        let _ = (end_point, control_point_1, control_point_2);
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.relativeCurve(to:controlPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "relativeCurve(to:controlPoint:)")
    )]
    pub fn relative_curve_to_control_point(&self, end_point: CgPoint, control_point: CgPoint) {
        let _ = (end_point, control_point);
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.lineWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineWidth"))]
    pub fn line_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSBezierPath.lineWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineWidth", set))]
    pub fn set_line_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.lineCapStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineCapStyle"))]
    pub fn line_cap_style(&self) -> NsBezierPathLineCapStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSBezierPath.lineCapStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineCapStyle", set))]
    pub fn set_line_cap_style(&self, value: NsBezierPathLineCapStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.lineJoinStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineJoinStyle"))]
    pub fn line_join_style(&self) -> NsBezierPathLineJoinStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSBezierPath.lineJoinStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineJoinStyle", set))]
    pub fn set_line_join_style(&self, value: NsBezierPathLineJoinStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.windingRule`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windingRule"))]
    pub fn winding_rule(&self) -> NsBezierPathWindingRule {
        match self.absent {}
    }

    /// Sets `AppKit.NSBezierPath.windingRule`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windingRule", set))]
    pub fn set_winding_rule(&self, value: NsBezierPathWindingRule) {
        let _ = value;
        match self.absent {}
    }
}

impl NsBezierPath {
    /// `AppKit.NSBezierPath.miterLimit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "miterLimit"))]
    pub fn miter_limit(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSBezierPath.miterLimit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "miterLimit", set))]
    pub fn set_miter_limit(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.flatness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "flatness"))]
    pub fn flatness(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSBezierPath.flatness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "flatness", set))]
    pub fn set_flatness(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.stroke()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stroke()"))]
    pub fn stroke(&self) {
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.fill()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fill()"))]
    pub fn fill(&self) {
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.addClip()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addClip()"))]
    pub fn add_clip(&self) {
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.setClip()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setClip()"))]
    pub fn set_clip(&self) {
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.flattened`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "flattened"))]
    pub fn flattened(&self) -> NsBezierPath {
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.reversed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "reversed"))]
    pub fn reversed(&self) -> NsBezierPath {
        match self.absent {}
    }
}

impl NsBezierPath {
    /// `AppKit.NSBezierPath.transform(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "transform(using:)"))]
    pub fn transform(&self, transform: &AffineTransform) {
        let _ = transform;
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.isEmpty`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEmpty"))]
    pub fn is_empty(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.currentPoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentPoint"))]
    pub fn current_point(&self) -> CgPoint {
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.controlPointBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "controlPointBounds"))]
    pub fn control_point_bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds"))]
    pub fn bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.elementCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "elementCount"))]
    pub fn element_count(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.element(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "element(at:)"))]
    pub fn element(&self, index: isize) -> NsBezierPathElementType {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.append(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "append(_:)"))]
    pub fn append(&self, path: &NsBezierPath) {
        let _ = path;
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.appendRect(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendRect(_:)"))]
    pub fn append_rect(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.appendOval(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendOval(in:)"))]
    pub fn append_oval(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }
}
