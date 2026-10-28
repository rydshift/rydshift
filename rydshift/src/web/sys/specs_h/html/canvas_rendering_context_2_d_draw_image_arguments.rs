// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The arguments of `CanvasRenderingContext2D::draw_image_with_canvas_image_source_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double_and_unrestricted_double`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct CanvasRenderingContext2DDrawImageArguments {
    pub image: CanvasImageSource,
    pub sx: f64,
    pub sy: f64,
    pub sw: f64,
    pub sh: f64,
    pub dx: f64,
    pub dy: f64,
    pub dw: f64,
    pub dh: f64,
}

/// The arguments of `CanvasRenderingContext2D::put_image_data_with_image_data_and_long_and_long_and_long_and_long_and_long_and_long`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct CanvasRenderingContext2DPutImageDataArguments<'a> {
    pub image_data: &'a ImageData,
    pub dx: i32,
    pub dy: i32,
    pub dirty_x: i32,
    pub dirty_y: i32,
    pub dirty_width: i32,
    pub dirty_height: i32,
}

/// The arguments of `CanvasRenderingContext2D::ellipse`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct CanvasRenderingContext2DEllipseArguments {
    pub x: f64,
    pub y: f64,
    pub radius_x: f64,
    pub radius_y: f64,
    pub rotation: f64,
    pub start_angle: f64,
    pub end_angle: f64,
}

/// The arguments of `CanvasRenderingContext2D::ellipse_with_counterclockwise`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct CanvasRenderingContext2DEllipseCounterclockwiseArguments {
    pub x: f64,
    pub y: f64,
    pub radius_x: f64,
    pub radius_y: f64,
    pub rotation: f64,
    pub start_angle: f64,
    pub end_angle: f64,
    pub counterclockwise: bool,
}

impl CanvasRenderingContext2D {
    /// `CanvasRenderingContext2D.canvas`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "canvas"))]
    pub fn canvas(&self) -> HtmlCanvasElement {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.getContextAttributes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getContextAttributes"))]
    pub fn get_context_attributes(&self) -> CanvasRenderingContext2DSettings {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.save`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "save"))]
    pub fn save(&self) {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.restore`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "restore"))]
    pub fn restore(&self) {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.reset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reset"))]
    pub fn reset(&self) {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.isContextLost`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.isContextLost`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isContextLost"))]
    pub fn is_context_lost(
        &self,
        feature: crate::web::sys::features::CanvasRenderingContext2DIsContextLost,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.scale`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scale"))]
    pub fn scale(&self, x: f64, y: f64) {
        let _ = (x, y);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.rotate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotate"))]
    pub fn rotate(&self, angle: f64) {
        let _ = angle;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.translate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "translate"))]
    pub fn translate(&self, x: f64, y: f64) {
        let _ = (x, y);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.transform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "transform"))]
    pub fn transform(&self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        let _ = (a, b, c, d, e, f);
        match self.absent {}
    }
}
