// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CanvasRenderingContext2D {
    /// `CanvasRenderingContext2D.createPattern`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createPattern", throws))]
    pub fn create_pattern(
        &self,
        image: CanvasImageSource,
        repetition: &str,
    ) -> Result<Option<CanvasPattern>, CanvasRenderingContext2DCreatePatternError> {
        let _ = (image, repetition);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.shadowOffsetX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "shadowOffsetX"))]
    pub fn shadow_offset_x(&self) -> f64 {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.shadowOffsetX`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "shadowOffsetX"))]
    pub fn set_shadow_offset_x(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.shadowOffsetY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "shadowOffsetY"))]
    pub fn shadow_offset_y(&self) -> f64 {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.shadowOffsetY`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "shadowOffsetY"))]
    pub fn set_shadow_offset_y(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.shadowBlur`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "shadowBlur"))]
    pub fn shadow_blur(&self) -> f64 {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.shadowBlur`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "shadowBlur"))]
    pub fn set_shadow_blur(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.shadowColor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "shadowColor"))]
    pub fn shadow_color(&self) -> String {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.shadowColor`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "shadowColor"))]
    pub fn set_shadow_color(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.filter`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.filter`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "filter"))]
    pub fn filter(
        &self,
        feature: crate::web::sys::features::CanvasRenderingContext2DFilter,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }
}

impl CanvasRenderingContext2D {
    /// `CanvasRenderingContext2D.filter`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.filter`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "filter"))]
    pub fn set_filter(
        &self,
        feature: crate::web::sys::features::CanvasRenderingContext2DFilter,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.clearRect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearRect"))]
    pub fn clear_rect(&self, x: f64, y: f64, w: f64, h: f64) {
        let _ = (x, y, w, h);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.fillRect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "fillRect"))]
    pub fn fill_rect(&self, x: f64, y: f64, w: f64, h: f64) {
        let _ = (x, y, w, h);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.strokeRect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "strokeRect"))]
    pub fn stroke_rect(&self, x: f64, y: f64, w: f64, h: f64) {
        let _ = (x, y, w, h);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.beginPath`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "beginPath"))]
    pub fn begin_path(&self) {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.fill`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "fill"))]
    pub fn fill(&self) {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.fill`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "fill"))]
    pub fn fill_with_canvas_fill_rule(&self, fill_rule: CanvasFillRule) {
        let _ = fill_rule;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.fill`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "fill"))]
    pub fn fill_with_path_2_d(&self, path: &Path2D) {
        let _ = path;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.fill`.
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

    /// `CanvasRenderingContext2D.stroke`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stroke"))]
    pub fn stroke(&self) {
        match self.absent {}
    }
}
