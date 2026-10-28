// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiBezierPath {
    /// `UIKit.UIBezierPath.init(rect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rect:)"))]
    pub fn with_rect(platform: Platform, rect: CgRect) -> UiBezierPath {
        let _ = rect;
        platform.never()
    }

    /// `UIKit.UIBezierPath.init(ovalIn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(ovalIn:)"))]
    pub fn with_oval_in(platform: Platform, rect: CgRect) -> UiBezierPath {
        let _ = rect;
        platform.never()
    }

    /// `UIKit.UIBezierPath.init(roundedRect:cornerRadius:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(roundedRect:cornerRadius:)")
    )]
    pub fn with_rounded_rect_corner_radius(
        platform: Platform,
        rect: CgRect,
        corner_radius: f64,
    ) -> UiBezierPath {
        let _ = (rect, corner_radius);
        platform.never()
    }

    /// `UIKit.UIBezierPath.init(roundedRect:byRoundingCorners:cornerRadii:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(roundedRect:byRoundingCorners:cornerRadii:)")
    )]
    pub fn with_rounded_rect_by_rounding_corners_corner_radii(
        platform: Platform,
        rect: CgRect,
        corners: UiRectCorner,
        corner_radii: CgSize,
    ) -> UiBezierPath {
        let _ = (rect, corners, corner_radii);
        platform.never()
    }

    /// `UIKit.UIBezierPath.init(arcCenter:radius:startAngle:endAngle:clockwise:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(arcCenter:radius:startAngle:endAngle:clockwise:)")
    )]
    pub fn with_arc_center_radius_start_angle_end_angle_clockwise(
        platform: Platform,
        center: CgPoint,
        radius: f64,
        start_angle: f64,
        end_angle: f64,
        clockwise: bool,
    ) -> UiBezierPath {
        let _ = (center, radius, start_angle, end_angle, clockwise);
        platform.never()
    }

    /// `UIKit.UIBezierPath.init(cgPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgPath:)"))]
    pub fn with_cg_path(platform: Platform, cg_path: &CgPath) -> UiBezierPath {
        let _ = cg_path;
        platform.never()
    }

    /// `UIKit.UIBezierPath.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiBezierPath {
        platform.never()
    }

    /// `UIKit.UIBezierPath.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UiBezierPath> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.UIBezierPath.cgPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cgPath"))]
    pub fn cg_path(&self) -> CgPath {
        match self.absent {}
    }

    /// Sets `UIKit.UIBezierPath.cgPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cgPath", set))]
    pub fn set_cg_path(&self, value: &CgPath) {
        let _ = value;
        match self.absent {}
    }
}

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
