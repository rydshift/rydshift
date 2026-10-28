// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl OffscreenCanvasRenderingContext2D {
    /// `OffscreenCanvasRenderingContext2D.createImageData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createImageData", throws))]
    pub fn create_image_data_with_long_and_long_and_image_data_settings(
        &self,
        sw: i32,
        sh: i32,
        settings: &ImageDataSettings,
    ) -> Result<ImageData, OffscreenCanvasRenderingContext2DCreateImageDataError> {
        let _ = (sw, sh, settings);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.createImageData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createImageData", throws))]
    pub fn create_image_data_with_image_data(
        &self,
        image_data: &ImageData,
    ) -> Result<ImageData, OffscreenCanvasRenderingContext2DCreateImageDataError> {
        let _ = image_data;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.getImageData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getImageData", throws))]
    pub fn get_image_data(
        &self,
        sx: i32,
        sy: i32,
        sw: i32,
        sh: i32,
    ) -> Result<ImageData, OffscreenCanvasRenderingContext2DGetImageDataError> {
        let _ = (sx, sy, sw, sh);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.getImageData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getImageData", throws))]
    pub fn get_image_data_with_settings(
        &self,
        sx: i32,
        sy: i32,
        sw: i32,
        sh: i32,
        settings: &ImageDataSettings,
    ) -> Result<ImageData, OffscreenCanvasRenderingContext2DGetImageDataError> {
        let _ = (sx, sy, sw, sh, settings);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.putImageData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "putImageData", throws))]
    pub fn put_image_data_with_image_data_and_long_and_long(
        &self,
        image_data: &ImageData,
        dx: i32,
        dy: i32,
    ) -> Result<(), JsError> {
        let _ = (image_data, dx, dy);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.putImageData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "putImageData", throws))]
    pub fn put_image_data_with_image_data_and_long_and_long_and_long_and_long_and_long_and_long(
        &self,
        arguments: OffscreenCanvasRenderingContext2DPutImageDataArguments<'_>,
    ) -> Result<(), JsError> {
        let _ = arguments;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.lineWidth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lineWidth"))]
    pub fn line_width(&self) -> f64 {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.lineWidth`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "lineWidth"))]
    pub fn set_line_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.lineCap`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lineCap"))]
    pub fn line_cap(&self) -> CanvasLineCap {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.lineCap`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "lineCap"))]
    pub fn set_line_cap(&self, value: CanvasLineCap) {
        let _ = value;
        match self.absent {}
    }
}

impl OffscreenCanvasRenderingContext2D {
    /// `OffscreenCanvasRenderingContext2D.lineJoin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lineJoin"))]
    pub fn line_join(&self) -> CanvasLineJoin {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.lineJoin`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "lineJoin"))]
    pub fn set_line_join(&self, value: CanvasLineJoin) {
        let _ = value;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.miterLimit`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "miterLimit"))]
    pub fn miter_limit(&self) -> f64 {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.miterLimit`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "miterLimit"))]
    pub fn set_miter_limit(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.setLineDash`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setLineDash"))]
    pub fn set_line_dash(&self, segments: &[f64]) {
        let _ = segments;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.getLineDash`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getLineDash"))]
    pub fn get_line_dash(&self) -> Vec<f64> {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.lineDashOffset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lineDashOffset"))]
    pub fn line_dash_offset(&self) -> f64 {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.lineDashOffset`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "lineDashOffset"))]
    pub fn set_line_dash_offset(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.lang`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.lang`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lang"))]
    pub fn lang(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DLang,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.lang`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.lang`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "lang"))]
    pub fn set_lang(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DLang,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
