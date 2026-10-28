// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsBezierPath {
    /// `AppKit.NSBezierPath.init(rect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rect:)"))]
    pub fn with_rect(platform: Platform, rect: CgRect) -> NsBezierPath {
        let _ = rect;
        platform.never()
    }

    /// `AppKit.NSBezierPath.init(ovalIn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(ovalIn:)"))]
    pub fn with_oval_in(platform: Platform, rect: CgRect) -> NsBezierPath {
        let _ = rect;
        platform.never()
    }

    /// `AppKit.NSBezierPath.init(roundedRect:xRadius:yRadius:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(roundedRect:xRadius:yRadius:)")
    )]
    pub fn with_rounded_rect_x_radius_y_radius(
        platform: Platform,
        rect: CgRect,
        x_radius: f64,
        y_radius: f64,
    ) -> NsBezierPath {
        let _ = (rect, x_radius, y_radius);
        platform.never()
    }

    /// `AppKit.NSBezierPath.init(cgPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgPath:)"))]
    pub fn with_cg_path(platform: Platform, cg_path: &CgPath) -> NsBezierPath {
        let _ = cg_path;
        platform.never()
    }

    /// `AppKit.NSBezierPath.cgPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cgPath"))]
    pub fn cg_path(&self) -> CgPath {
        match self.absent {}
    }

    /// Sets `AppKit.NSBezierPath.cgPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cgPath", set))]
    pub fn set_cg_path(&self, value: &CgPath) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.fill(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "fill(_:)"))]
    pub fn fill_cg_rect(platform: Platform, rect: CgRect) {
        let _ = rect;
        platform.never()
    }

    /// `AppKit.NSBezierPath.stroke(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "stroke(_:)"))]
    pub fn stroke_cg_rect(platform: Platform, rect: CgRect) {
        let _ = rect;
        platform.never()
    }

    /// `AppKit.NSBezierPath.clip(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "clip(_:)"))]
    pub fn clip(platform: Platform, rect: CgRect) {
        let _ = rect;
        platform.never()
    }

    /// `AppKit.NSBezierPath.strokeLine(from:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "strokeLine(from:to:)"))]
    pub fn stroke_line(platform: Platform, point_1: CgPoint, point_2: CgPoint) {
        let _ = (point_1, point_2);
        platform.never()
    }
}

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
