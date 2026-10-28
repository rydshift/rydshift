// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The arguments of `OffscreenCanvasRenderingContext2D::ellipse`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct OffscreenCanvasRenderingContext2DEllipseArguments {
    pub x: f64,
    pub y: f64,
    pub radius_x: f64,
    pub radius_y: f64,
    pub rotation: f64,
    pub start_angle: f64,
    pub end_angle: f64,
}

/// The arguments of `OffscreenCanvasRenderingContext2D::ellipse_with_counterclockwise`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct OffscreenCanvasRenderingContext2DEllipseCounterclockwiseArguments {
    pub x: f64,
    pub y: f64,
    pub radius_x: f64,
    pub radius_y: f64,
    pub rotation: f64,
    pub start_angle: f64,
    pub end_angle: f64,
    pub counterclockwise: bool,
}

impl OffscreenCanvasRenderingContext2D {
    /// `OffscreenCanvasRenderingContext2D.canvas`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "canvas"))]
    pub fn canvas(&self) -> OffscreenCanvas {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.getContextAttributes`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.getContextAttributes`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getContextAttributes"))]
    pub fn get_context_attributes(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DGetContextAttributes,
    ) -> CanvasRenderingContext2DSettings {
        let _ = feature;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.save`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "save"))]
    pub fn save(&self) {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.restore`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "restore"))]
    pub fn restore(&self) {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.reset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reset"))]
    pub fn reset(&self) {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.isContextLost`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.isContextLost`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isContextLost"))]
    pub fn is_context_lost(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DIsContextLost,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.scale`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scale"))]
    pub fn scale(&self, x: f64, y: f64) {
        let _ = (x, y);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.rotate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotate"))]
    pub fn rotate(&self, angle: f64) {
        let _ = angle;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.translate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "translate"))]
    pub fn translate(&self, x: f64, y: f64) {
        let _ = (x, y);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.transform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "transform"))]
    pub fn transform(&self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        let _ = (a, b, c, d, e, f);
        match self.absent {}
    }
}

impl OffscreenCanvasRenderingContext2D {
    /// `OffscreenCanvasRenderingContext2D.getTransform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getTransform", throws))]
    pub fn get_transform(&self) -> Result<DomMatrix, JsError> {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.setTransform`.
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

    /// `OffscreenCanvasRenderingContext2D.setTransform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setTransform"))]
    pub fn set_transform(&self) {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.setTransform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setTransform"))]
    pub fn set_transform_with_dom_matrix_2_d_init(&self, transform: &DomMatrix2DInit) {
        let _ = transform;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.resetTransform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "resetTransform", throws))]
    pub fn reset_transform(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.globalAlpha`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "globalAlpha"))]
    pub fn global_alpha(&self) -> f64 {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.globalAlpha`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "globalAlpha"))]
    pub fn set_global_alpha(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.globalCompositeOperation`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "globalCompositeOperation", throws)
    )]
    pub fn global_composite_operation(&self) -> Result<String, JsError> {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.globalCompositeOperation`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "globalCompositeOperation"))]
    pub fn set_global_composite_operation(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.imageSmoothingEnabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "imageSmoothingEnabled"))]
    pub fn image_smoothing_enabled(&self) -> bool {
        match self.absent {}
    }
}
