// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CanvasRenderingContext2D {
    /// `CanvasRenderingContext2D.getTransform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getTransform", throws))]
    pub fn get_transform(&self) -> Result<DomMatrix, JsError> {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.setTransform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setTransform"))]
    pub fn set_transform_with_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double(
        &self,
        a: f64,
        b: f64,
        c: f64,
        d: f64,
        e: f64,
        f: f64,
    ) {
        let _ = (a, b, c, d, e, f);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.setTransform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setTransform"))]
    pub fn set_transform(&self) {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.setTransform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setTransform"))]
    pub fn set_transform_with_dom_matrix_2_d_init(&self, transform: &DomMatrix2DInit) {
        let _ = transform;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.resetTransform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "resetTransform", throws))]
    pub fn reset_transform(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.globalAlpha`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "globalAlpha"))]
    pub fn global_alpha(&self) -> f64 {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.globalAlpha`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "globalAlpha"))]
    pub fn set_global_alpha(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.globalCompositeOperation`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "globalCompositeOperation", throws)
    )]
    pub fn global_composite_operation(&self) -> Result<String, JsError> {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.globalCompositeOperation`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "globalCompositeOperation"))]
    pub fn set_global_composite_operation(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.imageSmoothingEnabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "imageSmoothingEnabled"))]
    pub fn image_smoothing_enabled(&self) -> bool {
        match self.absent {}
    }
}

impl CanvasRenderingContext2D {
    /// `CanvasRenderingContext2D.imageSmoothingEnabled`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "imageSmoothingEnabled"))]
    pub fn set_image_smoothing_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.imageSmoothingQuality`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.imageSmoothingQuality`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "imageSmoothingQuality"))]
    pub fn image_smoothing_quality(
        &self,
        feature: crate::web::sys::features::CanvasRenderingContext2DImageSmoothingQuality,
    ) -> ImageSmoothingQuality {
        let _ = feature;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.imageSmoothingQuality`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.imageSmoothingQuality`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "imageSmoothingQuality"))]
    pub fn set_image_smoothing_quality(
        &self,
        feature: crate::web::sys::features::CanvasRenderingContext2DImageSmoothingQuality,
        value: ImageSmoothingQuality,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.strokeStyle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "strokeStyle"))]
    pub fn stroke_style(&self) -> StringOrCanvasGradientOrCanvasPattern {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.strokeStyle`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "strokeStyle"))]
    pub fn set_stroke_style(&self, value: StringOrCanvasGradientOrCanvasPattern) {
        let _ = value;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.fillStyle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fillStyle"))]
    pub fn fill_style(&self) -> StringOrCanvasGradientOrCanvasPattern {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.fillStyle`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fillStyle"))]
    pub fn set_fill_style(&self, value: StringOrCanvasGradientOrCanvasPattern) {
        let _ = value;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.createLinearGradient`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createLinearGradient"))]
    pub fn create_linear_gradient(&self, x_0: f64, y_0: f64, x_1: f64, y_1: f64) -> CanvasGradient {
        let _ = (x_0, y_0, x_1, y_1);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.createRadialGradient`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createRadialGradient", throws))]
    pub fn create_radial_gradient(
        &self,
        x_0: f64,
        y_0: f64,
        r_0: f64,
        x_1: f64,
        y_1: f64,
        r_1: f64,
    ) -> Result<CanvasGradient, JsError> {
        let _ = (x_0, y_0, r_0, x_1, y_1, r_1);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.createConicGradient`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createConicGradient"))]
    pub fn create_conic_gradient(&self, start_angle: f64, x: f64, y: f64) -> CanvasGradient {
        let _ = (start_angle, x, y);
        match self.absent {}
    }
}
