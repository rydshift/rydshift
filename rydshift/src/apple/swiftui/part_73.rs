// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Path {
    /// `SwiftUICore.Path.addCurve(to:control1:control2:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addCurve(to:control1:control2:)")
    )]
    pub fn add_curve(&mut self, end: CgPoint, control_1: CgPoint, control_2: CgPoint) {
        let _ = (end, control_1, control_2);
        match self.absent {}
    }

    /// `SwiftUICore.Path.closeSubpath()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "closeSubpath()"))]
    pub fn close_subpath(&mut self) {
        match self.absent {}
    }

    /// `SwiftUICore.Path.addRect(_:transform:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addRect(_:transform:)"))]
    pub fn add_rect(&mut self, rect: CgRect, transform: CgAffineTransform) {
        let _ = (rect, transform);
        match self.absent {}
    }

    /// `SwiftUICore.Path.addRoundedRect(in:cornerSize:style:transform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addRoundedRect(in:cornerSize:style:transform:)")
    )]
    pub fn add_rounded_rect_in_corner_size_style_transform(
        &mut self,
        rect: CgRect,
        corner_size: CgSize,
        style: RoundedCornerStyle,
        transform: CgAffineTransform,
    ) {
        let _ = (rect, corner_size, style, transform);
        match self.absent {}
    }

    /// `SwiftUICore.Path.addRoundedRect(in:cornerRadii:style:transform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addRoundedRect(in:cornerRadii:style:transform:)")
    )]
    pub fn add_rounded_rect_in_corner_radii_style_transform(
        &mut self,
        rect: CgRect,
        corner_radii: &RectangleCornerRadii,
        style: RoundedCornerStyle,
        transform: CgAffineTransform,
    ) {
        let _ = (rect, corner_radii, style, transform);
        match self.absent {}
    }

    /// `SwiftUICore.Path.addEllipse(in:transform:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addEllipse(in:transform:)"))]
    pub fn add_ellipse(&mut self, rect: CgRect, transform: CgAffineTransform) {
        let _ = (rect, transform);
        match self.absent {}
    }

    /// `SwiftUICore.Path.addRects(_:transform:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addRects(_:transform:)"))]
    pub fn add_rects(&mut self, rects: &[CgRect], transform: CgAffineTransform) {
        let _ = (rects, transform);
        match self.absent {}
    }

    /// `SwiftUICore.Path.addLines(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addLines(_:)"))]
    pub fn add_lines(&mut self, lines: &[CgPoint]) {
        let _ = lines;
        match self.absent {}
    }

    /// `SwiftUICore.Path.addRelativeArc(center:radius:startAngle:delta:transform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addRelativeArc(center:radius:startAngle:delta:transform:)")
    )]
    pub fn add_relative_arc(
        &mut self,
        center: CgPoint,
        radius: f64,
        start_angle: &Angle,
        delta: &Angle,
        transform: CgAffineTransform,
    ) {
        let _ = (center, radius, start_angle, delta, transform);
        match self.absent {}
    }

    /// `SwiftUICore.Path.addArc(center:radius:startAngle:endAngle:clockwise:transform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "addArc(center:radius:startAngle:endAngle:clockwise:transform:)"
        )
    )]
    pub fn add_arc_center_radius_start_angle_end_angle_clockwise_transform(
        &mut self,
        center: CgPoint,
        radius: f64,
        start_angle: &Angle,
        end_angle: &Angle,
        clockwise: bool,
        transform: CgAffineTransform,
    ) {
        let _ = (center, radius, start_angle, end_angle, clockwise, transform);
        match self.absent {}
    }
}

impl Path {
    /// `SwiftUICore.Path.addArc(tangent1End:tangent2End:radius:transform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addArc(tangent1End:tangent2End:radius:transform:)")
    )]
    pub fn add_arc_tangent1_end_tangent2_end_radius_transform(
        &mut self,
        tangent_1_end: CgPoint,
        tangent_2_end: CgPoint,
        radius: f64,
        transform: CgAffineTransform,
    ) {
        let _ = (tangent_1_end, tangent_2_end, radius, transform);
        match self.absent {}
    }

    /// `SwiftUICore.Path.addPath(_:transform:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addPath(_:transform:)"))]
    pub fn add_path(&mut self, path: &Path, transform: CgAffineTransform) {
        let _ = (path, transform);
        match self.absent {}
    }

    /// `SwiftUICore.Path.currentPoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentPoint"))]
    pub fn current_point(&self) -> Option<CgPoint> {
        match self.absent {}
    }

    /// `SwiftUICore.Path.normalized(eoFill:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "normalized(eoFill:)"))]
    pub fn normalized(&self, eo_fill: bool) -> Path {
        let _ = eo_fill;
        match self.absent {}
    }

    /// `SwiftUICore.Path.intersection(_:eoFill:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersection(_:eoFill:)"))]
    pub fn intersection(&self, other: &Path, eo_fill: bool) -> Path {
        let _ = (other, eo_fill);
        match self.absent {}
    }

    /// `SwiftUICore.Path.union(_:eoFill:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "union(_:eoFill:)"))]
    pub fn union_(&self, other: &Path, eo_fill: bool) -> Path {
        let _ = (other, eo_fill);
        match self.absent {}
    }

    /// `SwiftUICore.Path.subtracting(_:eoFill:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "subtracting(_:eoFill:)"))]
    pub fn subtracting(&self, other: &Path, eo_fill: bool) -> Path {
        let _ = (other, eo_fill);
        match self.absent {}
    }

    /// `SwiftUICore.Path.symmetricDifference(_:eoFill:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "symmetricDifference(_:eoFill:)")
    )]
    pub fn symmetric_difference(&self, other: &Path, eo_fill: bool) -> Path {
        let _ = (other, eo_fill);
        match self.absent {}
    }

    /// `SwiftUICore.Path.lineIntersection(_:eoFill:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lineIntersection(_:eoFill:)"))]
    pub fn line_intersection(&self, other: &Path, eo_fill: bool) -> Path {
        let _ = (other, eo_fill);
        match self.absent {}
    }

    /// `SwiftUICore.Path.lineSubtraction(_:eoFill:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lineSubtraction(_:eoFill:)"))]
    pub fn line_subtraction(&self, other: &Path, eo_fill: bool) -> Path {
        let _ = (other, eo_fill);
        match self.absent {}
    }
}

impl Path {
    /// `SwiftUICore.Path.applying(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "applying(_:)"))]
    pub fn applying(&self, transform: CgAffineTransform) -> Path {
        let _ = transform;
        match self.absent {}
    }

    /// `SwiftUICore.Path.offsetBy(dx:dy:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "offsetBy(dx:dy:)"))]
    pub fn offset_by(&self, dx: f64, dy: f64) -> Path {
        let _ = (dx, dy);
        match self.absent {}
    }
}

/// `SwiftUI.PencilDoubleTapGestureValue`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PencilDoubleTapGestureValue")
)]
pub struct PencilDoubleTapGestureValue {
    pub(crate) absent: Absent,
}

impl Clone for PencilDoubleTapGestureValue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
