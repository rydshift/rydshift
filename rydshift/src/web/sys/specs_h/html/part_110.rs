// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CanvasGradient {
    /// `CanvasGradient.addColorStop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addColorStop", throws))]
    pub fn add_color_stop(
        &self,
        offset: f64,
        color: &str,
    ) -> Result<(), CanvasGradientAddColorStopError> {
        let _ = (offset, color);
        match self.absent {}
    }
}

/// `CanvasPattern`: [MDN](https://developer.mozilla.org/docs/Web/API/CanvasPattern).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CanvasPattern"))]
pub struct CanvasPattern {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for CanvasPattern {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CanvasPattern {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CanvasPattern {}

impl Handle for CanvasPattern {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CanvasPattern {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CanvasPattern"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CanvasPattern {
    /// `CanvasPattern.setTransform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setTransform"))]
    pub fn set_transform(&self) {
        match self.absent {}
    }

    /// `CanvasPattern.setTransform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setTransform"))]
    pub fn set_transform_with_transform(&self, transform: &DomMatrix2DInit) {
        let _ = transform;
        match self.absent {}
    }
}

/// `TextMetrics`: [MDN](https://developer.mozilla.org/docs/Web/API/TextMetrics).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TextMetrics"))]
pub struct TextMetrics {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for TextMetrics {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TextMetrics {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TextMetrics {}

impl Handle for TextMetrics {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TextMetrics {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TextMetrics"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TextMetrics {
    /// `TextMetrics.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> f64 {
        match self.absent {}
    }

    /// `TextMetrics.actualBoundingBoxLeft`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "actualBoundingBoxLeft"))]
    pub fn actual_bounding_box_left(&self) -> f64 {
        match self.absent {}
    }

    /// `TextMetrics.actualBoundingBoxRight`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "actualBoundingBoxRight"))]
    pub fn actual_bounding_box_right(&self) -> f64 {
        match self.absent {}
    }

    /// `TextMetrics.fontBoundingBoxAscent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fontBoundingBoxAscent"))]
    pub fn font_bounding_box_ascent(&self) -> f64 {
        match self.absent {}
    }

    /// `TextMetrics.fontBoundingBoxDescent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fontBoundingBoxDescent"))]
    pub fn font_bounding_box_descent(&self) -> f64 {
        match self.absent {}
    }

    /// `TextMetrics.actualBoundingBoxAscent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "actualBoundingBoxAscent"))]
    pub fn actual_bounding_box_ascent(&self) -> f64 {
        match self.absent {}
    }

    /// `TextMetrics.actualBoundingBoxDescent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "actualBoundingBoxDescent"))]
    pub fn actual_bounding_box_descent(&self) -> f64 {
        match self.absent {}
    }

    /// `TextMetrics.emHeightAscent`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.TextMetrics.emHeightAscent`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "emHeightAscent"))]
    pub fn em_height_ascent(
        &self,
        feature: crate::web::sys::features::TextMetricsEmHeightAscent,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `TextMetrics.emHeightDescent`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.TextMetrics.emHeightDescent`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "emHeightDescent"))]
    pub fn em_height_descent(
        &self,
        feature: crate::web::sys::features::TextMetricsEmHeightDescent,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `TextMetrics.hangingBaseline`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hangingBaseline"))]
    pub fn hanging_baseline(&self) -> f64 {
        match self.absent {}
    }
}

impl TextMetrics {
    /// `TextMetrics.alphabeticBaseline`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "alphabeticBaseline"))]
    pub fn alphabetic_baseline(&self) -> f64 {
        match self.absent {}
    }

    /// `TextMetrics.ideographicBaseline`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ideographicBaseline"))]
    pub fn ideographic_baseline(&self) -> f64 {
        match self.absent {}
    }
}
