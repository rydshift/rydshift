// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CanvasRenderingContext2D {
    /// `CanvasRenderingContext2D.stroke`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stroke"))]
    pub fn stroke_with_path_2_d(&self, path: &Path2D) {
        let _ = path;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.clip`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clip"))]
    pub fn clip(&self) {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.clip`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clip"))]
    pub fn clip_with_canvas_fill_rule(&self, fill_rule: CanvasFillRule) {
        let _ = fill_rule;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.clip`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clip"))]
    pub fn clip_with_path_2_d(&self, path: &Path2D) {
        let _ = path;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.clip`.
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

    /// `CanvasRenderingContext2D.isPointInPath`.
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

    /// `CanvasRenderingContext2D.isPointInPath`.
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

    /// `CanvasRenderingContext2D.isPointInPath`.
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

    /// `CanvasRenderingContext2D.isPointInPath`.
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

    /// `CanvasRenderingContext2D.isPointInStroke`.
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

impl CanvasRenderingContext2D {
    /// `CanvasRenderingContext2D.isPointInStroke`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isPointInStroke"))]
    pub fn is_point_in_stroke_with_path_2_d_and_unrestricted_double_and_unrestricted_double(
        &self,
        path: &Path2D,
        x: f64,
        y: f64,
    ) -> bool {
        let _ = (path, x, y);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.drawFocusIfNeeded`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawFocusIfNeeded", throws))]
    pub fn draw_focus_if_needed_with_element(&self, element: &Element) -> Result<(), JsError> {
        let _ = element;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.drawFocusIfNeeded`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawFocusIfNeeded", throws))]
    pub fn draw_focus_if_needed_with_path_2_d_and_element(
        &self,
        path: &Path2D,
        element: &Element,
    ) -> Result<(), JsError> {
        let _ = (path, element);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.fillText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "fillText"))]
    pub fn fill_text(&self, text: &str, x: f64, y: f64) {
        let _ = (text, x, y);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.fillText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "fillText"))]
    pub fn fill_text_with_max_width(&self, text: &str, x: f64, y: f64, max_width: f64) {
        let _ = (text, x, y, max_width);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.strokeText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "strokeText", throws))]
    pub fn stroke_text(&self, text: &str, x: f64, y: f64) -> Result<(), JsError> {
        let _ = (text, x, y);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.strokeText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "strokeText", throws))]
    pub fn stroke_text_with_max_width(
        &self,
        text: &str,
        x: f64,
        y: f64,
        max_width: f64,
    ) -> Result<(), JsError> {
        let _ = (text, x, y, max_width);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.measureText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "measureText", throws))]
    pub fn measure_text(&self, text: &str) -> Result<TextMetrics, JsError> {
        let _ = text;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.drawImage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawImage", throws))]
    pub fn draw_image_with_canvas_image_source_and_unrestricted_double_and_unrestricted_double(
        &self,
        image: CanvasImageSource,
        dx: f64,
        dy: f64,
    ) -> Result<(), InvalidStateError> {
        let _ = (image, dx, dy);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.drawImage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawImage", throws))]
    pub fn draw_image_with_canvas_image_source_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double(
        &self,
        image: CanvasImageSource,
        dx: f64,
        dy: f64,
        dw: f64,
        dh: f64,
    ) -> Result<(), InvalidStateError> {
        let _ = (image, dx, dy, dw, dh);
        match self.absent {}
    }
}
