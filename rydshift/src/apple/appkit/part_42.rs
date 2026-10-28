// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsBezierPath {
    /// `AppKit.NSBezierPath.defaultMiterLimit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultMiterLimit"))]
    pub fn default_miter_limit(platform: Platform) -> f64 {
        platform.never()
    }

    /// Sets `AppKit.NSBezierPath.defaultMiterLimit`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultMiterLimit", set)
    )]
    pub fn set_default_miter_limit(platform: Platform, value: f64) {
        let _ = value;
        platform.never()
    }

    /// `AppKit.NSBezierPath.defaultFlatness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultFlatness"))]
    pub fn default_flatness(platform: Platform) -> f64 {
        platform.never()
    }

    /// Sets `AppKit.NSBezierPath.defaultFlatness`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultFlatness", set)
    )]
    pub fn set_default_flatness(platform: Platform, value: f64) {
        let _ = value;
        platform.never()
    }

    /// `AppKit.NSBezierPath.defaultWindingRule`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultWindingRule"))]
    pub fn default_winding_rule(platform: Platform) -> NsBezierPathWindingRule {
        platform.never()
    }

    /// Sets `AppKit.NSBezierPath.defaultWindingRule`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultWindingRule", set)
    )]
    pub fn set_default_winding_rule(platform: Platform, value: NsBezierPathWindingRule) {
        let _ = value;
        platform.never()
    }

    /// `AppKit.NSBezierPath.defaultLineCapStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultLineCapStyle")
    )]
    pub fn default_line_cap_style(platform: Platform) -> NsBezierPathLineCapStyle {
        platform.never()
    }

    /// Sets `AppKit.NSBezierPath.defaultLineCapStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultLineCapStyle", set)
    )]
    pub fn set_default_line_cap_style(platform: Platform, value: NsBezierPathLineCapStyle) {
        let _ = value;
        platform.never()
    }

    /// `AppKit.NSBezierPath.defaultLineJoinStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultLineJoinStyle")
    )]
    pub fn default_line_join_style(platform: Platform) -> NsBezierPathLineJoinStyle {
        platform.never()
    }

    /// Sets `AppKit.NSBezierPath.defaultLineJoinStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultLineJoinStyle", set)
    )]
    pub fn set_default_line_join_style(platform: Platform, value: NsBezierPathLineJoinStyle) {
        let _ = value;
        platform.never()
    }
}

impl NsBezierPath {
    /// `AppKit.NSBezierPath.defaultLineWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultLineWidth"))]
    pub fn default_line_width(platform: Platform) -> f64 {
        platform.never()
    }

    /// Sets `AppKit.NSBezierPath.defaultLineWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultLineWidth", set)
    )]
    pub fn set_default_line_width(platform: Platform, value: f64) {
        let _ = value;
        platform.never()
    }

    /// `AppKit.NSBezierPath.move(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "move(to:)"))]
    pub fn move_(&self, point: CgPoint) {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.line(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "line(to:)"))]
    pub fn line(&self, point: CgPoint) {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.curve(to:controlPoint1:controlPoint2:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "curve(to:controlPoint1:controlPoint2:)")
    )]
    pub fn curve_to_control_point1_control_point2(
        &self,
        end_point: CgPoint,
        control_point_1: CgPoint,
        control_point_2: CgPoint,
    ) {
        let _ = (end_point, control_point_1, control_point_2);
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.curve(to:controlPoint:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "curve(to:controlPoint:)"))]
    pub fn curve_to_control_point(&self, end_point: CgPoint, control_point: CgPoint) {
        let _ = (end_point, control_point);
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.close()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "close()"))]
    pub fn close(&self) {
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.removeAllPoints()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllPoints()"))]
    pub fn remove_all_points(&self) {
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.relativeMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "relativeMove(to:)"))]
    pub fn relative_move(&self, point: CgPoint) {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.relativeLine(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "relativeLine(to:)"))]
    pub fn relative_line(&self, point: CgPoint) {
        let _ = point;
        match self.absent {}
    }
}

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
