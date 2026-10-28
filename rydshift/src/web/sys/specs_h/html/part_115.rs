// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl OffscreenCanvasRenderingContext2D {
    /// `OffscreenCanvasRenderingContext2D.imageSmoothingEnabled`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "imageSmoothingEnabled"))]
    pub fn set_image_smoothing_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.imageSmoothingQuality`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.imageSmoothingQuality`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "imageSmoothingQuality"))]
    pub fn image_smoothing_quality(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DImageSmoothingQuality,
    ) -> ImageSmoothingQuality {
        let _ = feature;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.imageSmoothingQuality`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.imageSmoothingQuality`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "imageSmoothingQuality"))]
    pub fn set_image_smoothing_quality(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DImageSmoothingQuality,
        value: ImageSmoothingQuality,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.strokeStyle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "strokeStyle"))]
    pub fn stroke_style(&self) -> StringOrCanvasGradientOrCanvasPattern {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.strokeStyle`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "strokeStyle"))]
    pub fn set_stroke_style(&self, value: StringOrCanvasGradientOrCanvasPattern) {
        let _ = value;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.fillStyle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fillStyle"))]
    pub fn fill_style(&self) -> StringOrCanvasGradientOrCanvasPattern {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.fillStyle`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fillStyle"))]
    pub fn set_fill_style(&self, value: StringOrCanvasGradientOrCanvasPattern) {
        let _ = value;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.createLinearGradient`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createLinearGradient"))]
    pub fn create_linear_gradient(&self, x_0: f64, y_0: f64, x_1: f64, y_1: f64) -> CanvasGradient {
        let _ = (x_0, y_0, x_1, y_1);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.createRadialGradient`.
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

    /// `OffscreenCanvasRenderingContext2D.createConicGradient`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createConicGradient"))]
    pub fn create_conic_gradient(&self, start_angle: f64, x: f64, y: f64) -> CanvasGradient {
        let _ = (start_angle, x, y);
        match self.absent {}
    }
}

impl OffscreenCanvasRenderingContext2D {
    /// `OffscreenCanvasRenderingContext2D.createPattern`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createPattern", throws))]
    pub fn create_pattern(
        &self,
        image: CanvasImageSource,
        repetition: &str,
    ) -> Result<Option<CanvasPattern>, OffscreenCanvasRenderingContext2DCreatePatternError> {
        let _ = (image, repetition);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.shadowOffsetX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "shadowOffsetX"))]
    pub fn shadow_offset_x(&self) -> f64 {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.shadowOffsetX`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "shadowOffsetX"))]
    pub fn set_shadow_offset_x(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.shadowOffsetY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "shadowOffsetY"))]
    pub fn shadow_offset_y(&self) -> f64 {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.shadowOffsetY`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "shadowOffsetY"))]
    pub fn set_shadow_offset_y(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.shadowBlur`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "shadowBlur"))]
    pub fn shadow_blur(&self) -> f64 {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.shadowBlur`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "shadowBlur"))]
    pub fn set_shadow_blur(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.shadowColor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "shadowColor"))]
    pub fn shadow_color(&self) -> String {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.shadowColor`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "shadowColor"))]
    pub fn set_shadow_color(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.filter`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.filter`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "filter"))]
    pub fn filter(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DFilter,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }
}
