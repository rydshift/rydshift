// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CanvasRenderingContext2D {
    /// `CanvasRenderingContext2D.wordSpacing`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.wordSpacing`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "wordSpacing"))]
    pub fn word_spacing(
        &self,
        feature: crate::web::sys::features::CanvasRenderingContext2DWordSpacing,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.wordSpacing`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.wordSpacing`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "wordSpacing"))]
    pub fn set_word_spacing(
        &self,
        feature: crate::web::sys::features::CanvasRenderingContext2DWordSpacing,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.closePath`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "closePath"))]
    pub fn close_path(&self) {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.moveTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "moveTo"))]
    pub fn move_to(&self, x: f64, y: f64) {
        let _ = (x, y);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.lineTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "lineTo"))]
    pub fn line_to(&self, x: f64, y: f64) {
        let _ = (x, y);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.quadraticCurveTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "quadraticCurveTo"))]
    pub fn quadratic_curve_to(&self, cpx: f64, cpy: f64, x: f64, y: f64) {
        let _ = (cpx, cpy, x, y);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.bezierCurveTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bezierCurveTo"))]
    pub fn bezier_curve_to(
        &self,
        cp_1_x: f64,
        cp_1_y: f64,
        cp_2_x: f64,
        cp_2_y: f64,
        x: f64,
        y: f64,
    ) {
        let _ = (cp_1_x, cp_1_y, cp_2_x, cp_2_y, x, y);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.arcTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "arcTo", throws))]
    pub fn arc_to(
        &self,
        x_1: f64,
        y_1: f64,
        x_2: f64,
        y_2: f64,
        radius: f64,
    ) -> Result<(), IndexSizeError> {
        let _ = (x_1, y_1, x_2, y_2, radius);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.rect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rect"))]
    pub fn rect(&self, x: f64, y: f64, w: f64, h: f64) {
        let _ = (x, y, w, h);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.roundRect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "roundRect", throws))]
    pub fn round_rect(&self, x: f64, y: f64, w: f64, h: f64) -> Result<(), RangeError> {
        let _ = (x, y, w, h);
        match self.absent {}
    }
}

impl CanvasRenderingContext2D {
    /// `CanvasRenderingContext2D.roundRect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "roundRect", throws))]
    pub fn round_rect_with_radii(
        &self,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        radii: UnrestrictedDoubleOrDomPointInitOrValueSequence,
    ) -> Result<(), RangeError> {
        let _ = (x, y, w, h, radii);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.arc`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "arc", throws))]
    pub fn arc(
        &self,
        x: f64,
        y: f64,
        radius: f64,
        start_angle: f64,
        end_angle: f64,
    ) -> Result<(), JsError> {
        let _ = (x, y, radius, start_angle, end_angle);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.arc`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "arc", throws))]
    pub fn arc_with_counterclockwise(
        &self,
        x: f64,
        y: f64,
        radius: f64,
        start_angle: f64,
        end_angle: f64,
        counterclockwise: bool,
    ) -> Result<(), JsError> {
        let _ = (x, y, radius, start_angle, end_angle, counterclockwise);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.ellipse`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "ellipse", throws))]
    pub fn ellipse(
        &self,
        arguments: CanvasRenderingContext2DEllipseArguments,
    ) -> Result<(), JsError> {
        let _ = arguments;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.ellipse`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "ellipse", throws))]
    pub fn ellipse_with_counterclockwise(
        &self,
        arguments: CanvasRenderingContext2DEllipseCounterclockwiseArguments,
    ) -> Result<(), JsError> {
        let _ = arguments;
        match self.absent {}
    }
}

/// `CanvasGradient`: [MDN](https://developer.mozilla.org/docs/Web/API/CanvasGradient).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CanvasGradient"))]
pub struct CanvasGradient {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for CanvasGradient {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CanvasGradient {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CanvasGradient {}

impl Handle for CanvasGradient {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CanvasGradient {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CanvasGradient"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
