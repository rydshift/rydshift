// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl OffscreenCanvasRenderingContext2D {
    /// `OffscreenCanvasRenderingContext2D.filter`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.filter`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "filter"))]
    pub fn set_filter(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DFilter,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.clearRect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearRect"))]
    pub fn clear_rect(&self, x: f64, y: f64, w: f64, h: f64) {
        let _ = (x, y, w, h);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.fillRect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "fillRect"))]
    pub fn fill_rect(&self, x: f64, y: f64, w: f64, h: f64) {
        let _ = (x, y, w, h);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.strokeRect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "strokeRect"))]
    pub fn stroke_rect(&self, x: f64, y: f64, w: f64, h: f64) {
        let _ = (x, y, w, h);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.beginPath`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "beginPath"))]
    pub fn begin_path(&self) {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.fill`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "fill"))]
    pub fn fill(&self) {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.fill`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "fill"))]
    pub fn fill_with_canvas_fill_rule(&self, fill_rule: CanvasFillRule) {
        let _ = fill_rule;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.fill`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "fill"))]
    pub fn fill_with_path_2_d(&self, path: &Path2D) {
        let _ = path;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.fill`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "fill"))]
    pub fn fill_with_path_2_d_and_canvas_fill_rule(
        &self,
        path: &Path2D,
        fill_rule: CanvasFillRule,
    ) {
        let _ = (path, fill_rule);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.stroke`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stroke"))]
    pub fn stroke(&self) {
        match self.absent {}
    }
}

impl OffscreenCanvasRenderingContext2D {
    /// `OffscreenCanvasRenderingContext2D.stroke`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stroke"))]
    pub fn stroke_with_path_2_d(&self, path: &Path2D) {
        let _ = path;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.clip`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clip"))]
    pub fn clip(&self) {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.clip`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clip"))]
    pub fn clip_with_canvas_fill_rule(&self, fill_rule: CanvasFillRule) {
        let _ = fill_rule;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.clip`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clip"))]
    pub fn clip_with_path_2_d(&self, path: &Path2D) {
        let _ = path;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.clip`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clip"))]
    pub fn clip_with_path_2_d_and_canvas_fill_rule(
        &self,
        path: &Path2D,
        fill_rule: CanvasFillRule,
    ) {
        let _ = (path, fill_rule);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.isPointInPath`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isPointInPath"))]
    pub fn is_point_in_path_with_unrestricted_double_and_unrestricted_double(
        &self,
        x: f64,
        y: f64,
    ) -> bool {
        let _ = (x, y);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.isPointInPath`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isPointInPath"))]
    pub fn is_point_in_path_with_unrestricted_double_and_unrestricted_double_and_canvas_fill_rule(
        &self,
        x: f64,
        y: f64,
        fill_rule: CanvasFillRule,
    ) -> bool {
        let _ = (x, y, fill_rule);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.isPointInPath`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isPointInPath"))]
    pub fn is_point_in_path_with_path_2_d_and_unrestricted_double_and_unrestricted_double(
        &self,
        path: &Path2D,
        x: f64,
        y: f64,
    ) -> bool {
        let _ = (path, x, y);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.isPointInPath`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isPointInPath"))]
    pub fn is_point_in_path_with_path_2_d_and_unrestricted_double_and_unrestricted_double_and_canvas_fill_rule(
        &self,
        path: &Path2D,
        x: f64,
        y: f64,
        fill_rule: CanvasFillRule,
    ) -> bool {
        let _ = (path, x, y, fill_rule);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.isPointInStroke`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isPointInStroke"))]
    pub fn is_point_in_stroke_with_unrestricted_double_and_unrestricted_double(
        &self,
        x: f64,
        y: f64,
    ) -> bool {
        let _ = (x, y);
        match self.absent {}
    }
}
