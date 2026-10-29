// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CgContext {
    /// `CoreGraphics.CGContext.setLineDash(phase:lengths:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setLineDash(phase:lengths:)", measured = "lengths")
    )]
    pub fn set_line_dash(&self, phase: f64, lengths: &[f64]) {
        let _ = (phase, lengths);
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.move(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "move(to:)"))]
    pub fn move_(&self, point: CgPoint) {
        let _ = point;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.addLine(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addLine(to:)"))]
    pub fn add_line(&self, point: CgPoint) {
        let _ = point;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.addCurve(to:control1:control2:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addCurve(to:control1:control2:)")
    )]
    pub fn add_curve(&self, end: CgPoint, control_1: CgPoint, control_2: CgPoint) {
        let _ = (end, control_1, control_2);
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.addQuadCurve(to:control:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addQuadCurve(to:control:)"))]
    pub fn add_quad_curve(&self, end: CgPoint, control: CgPoint) {
        let _ = (end, control);
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.addRects(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addRects(_:)"))]
    pub fn add_rects(&self, rects: &[CgRect]) {
        let _ = rects;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.addLines(between:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addLines(between:)"))]
    pub fn add_lines(&self, points: &[CgPoint]) {
        let _ = points;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.addArc(center:radius:startAngle:endAngle:clockwise:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addArc(center:radius:startAngle:endAngle:clockwise:)")
    )]
    pub fn add_arc_center_radius_start_angle_end_angle_clockwise(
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

    /// `CoreGraphics.CGContext.addArc(tangent1End:tangent2End:radius:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addArc(tangent1End:tangent2End:radius:)")
    )]
    pub fn add_arc_tangent1_end_tangent2_end_radius(
        &self,
        tangent_1_end: CgPoint,
        tangent_2_end: CgPoint,
        radius: f64,
    ) {
        let _ = (tangent_1_end, tangent_2_end, radius);
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.fillPath(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fillPath(using:)"))]
    pub fn fill_path(&self, rule: CgPathFillRule) {
        let _ = rule;
        match self.absent {}
    }
}

impl CgContext {
    /// `CoreGraphics.CGContext.clip(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "clip(using:)"))]
    pub fn clip_using(&self, rule: CgPathFillRule) {
        let _ = rule;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.strokeLineSegments(between:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "strokeLineSegments(between:)")
    )]
    pub fn stroke_line_segments(&self, points: &[CgPoint]) {
        let _ = points;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.draw(_:in:byTiling:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:in:byTiling:)"))]
    pub fn draw_in_by_tiling(&self, image: &CgImage, rect: CgRect, by_tiling: bool) {
        let _ = (image, rect, by_tiling);
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.textPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textPosition"))]
    pub fn text_position(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `CoreGraphics.CGContext.textPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textPosition", set))]
    pub fn set_text_position(&self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.showGlyphs(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "showGlyphs(_:at:)"))]
    pub fn show_glyphs(&self, glyphs: &[u16], positions: &[CgPoint]) {
        let _ = (glyphs, positions);
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.draw(_:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:in:)"))]
    pub fn draw_in(&self, layer: &CgLayer, rect: CgRect) {
        let _ = (layer, rect);
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.draw(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:at:)"))]
    pub fn draw_at(&self, layer: &CgLayer, point: CgPoint) {
        let _ = (layer, point);
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.saveGState()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "saveGState()"))]
    pub fn save_g_state(&self) {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.restoreGState()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "restoreGState()"))]
    pub fn restore_g_state(&self) {
        match self.absent {}
    }
}
