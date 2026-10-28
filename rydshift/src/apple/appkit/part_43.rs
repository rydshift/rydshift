// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsBezierPath {
    /// `AppKit.NSBezierPath.appendArc(withCenter:radius:startAngle:endAngle:clockwise:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "appendArc(withCenter:radius:startAngle:endAngle:clockwise:)"
        )
    )]
    pub fn append_arc_with_center_radius_start_angle_end_angle_clockwise(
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

    /// `AppKit.NSBezierPath.appendArc(withCenter:radius:startAngle:endAngle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendArc(withCenter:radius:startAngle:endAngle:)")
    )]
    pub fn append_arc_with_center_radius_start_angle_end_angle(
        &self,
        center: CgPoint,
        radius: f64,
        start_angle: f64,
        end_angle: f64,
    ) {
        let _ = (center, radius, start_angle, end_angle);
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.appendArc(from:to:radius:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendArc(from:to:radius:)"))]
    pub fn append_arc_from_to_radius(&self, point_1: CgPoint, point_2: CgPoint, radius: f64) {
        let _ = (point_1, point_2, radius);
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.append(withCGGlyph:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "append(withCGGlyph:in:)"))]
    pub fn append_with_cg_glyph_in(&self, glyph: u16, font: &NsFont) {
        let _ = (glyph, font);
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.appendRoundedRect(_:xRadius:yRadius:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendRoundedRect(_:xRadius:yRadius:)")
    )]
    pub fn append_rounded_rect(&self, rect: CgRect, x_radius: f64, y_radius: f64) {
        let _ = (rect, x_radius, y_radius);
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, point: CgPoint) -> bool {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsBezierPath> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSBezierPath.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsBezierPath {
        platform.never()
    }
}
