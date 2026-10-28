// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl OffscreenCanvasRenderingContext2D {
    /// `OffscreenCanvasRenderingContext2D.isPointInStroke`.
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

    /// `OffscreenCanvasRenderingContext2D.fillText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "fillText"))]
    pub fn fill_text(&self, text: &str, x: f64, y: f64) {
        let _ = (text, x, y);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.fillText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "fillText"))]
    pub fn fill_text_with_max_width(&self, text: &str, x: f64, y: f64, max_width: f64) {
        let _ = (text, x, y, max_width);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.strokeText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "strokeText", throws))]
    pub fn stroke_text(&self, text: &str, x: f64, y: f64) -> Result<(), JsError> {
        let _ = (text, x, y);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.strokeText`.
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

    /// `OffscreenCanvasRenderingContext2D.measureText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "measureText", throws))]
    pub fn measure_text(&self, text: &str) -> Result<TextMetrics, JsError> {
        let _ = text;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.drawImage`.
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

    /// `OffscreenCanvasRenderingContext2D.drawImage`.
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

    /// `OffscreenCanvasRenderingContext2D.drawImage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawImage", throws))]
    pub fn draw_image_with_canvas_image_source_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double(
        &self,
        arguments: OffscreenCanvasRenderingContext2DDrawImageArguments,
    ) -> Result<(), InvalidStateError> {
        let _ = arguments;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.createImageData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createImageData", throws))]
    pub fn create_image_data_with_long_and_long(
        &self,
        sw: i32,
        sh: i32,
    ) -> Result<ImageData, OffscreenCanvasRenderingContext2DCreateImageDataError> {
        let _ = (sw, sh);
        match self.absent {}
    }
}
