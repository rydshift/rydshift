// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgTransform {
    /// `SVGTransform.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> u16 {
        match self.absent {}
    }

    /// `SVGTransform.angle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "angle"))]
    pub fn angle(&self) -> f32 {
        match self.absent {}
    }

    /// `SVGTransform.setMatrix`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setMatrix", throws))]
    pub fn set_matrix(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `SVGTransform.setMatrix`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setMatrix", throws))]
    pub fn set_matrix_with_matrix(&self, matrix: &DomMatrix2DInit) -> Result<(), JsError> {
        let _ = matrix;
        match self.absent {}
    }

    /// `SVGTransform.setTranslate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setTranslate", throws))]
    pub fn set_translate(&self, tx: f32, ty: f32) -> Result<(), JsError> {
        let _ = (tx, ty);
        match self.absent {}
    }

    /// `SVGTransform.setScale`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setScale", throws))]
    pub fn set_scale(&self, sx: f32, sy: f32) -> Result<(), JsError> {
        let _ = (sx, sy);
        match self.absent {}
    }

    /// `SVGTransform.setRotate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setRotate", throws))]
    pub fn set_rotate(&self, angle: f32, cx: f32, cy: f32) -> Result<(), JsError> {
        let _ = (angle, cx, cy);
        match self.absent {}
    }

    /// `SVGTransform.setSkewX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setSkewX", throws))]
    pub fn set_skew_x(&self, angle: f32) -> Result<(), JsError> {
        let _ = angle;
        match self.absent {}
    }

    /// `SVGTransform.setSkewY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setSkewY", throws))]
    pub fn set_skew_y(&self, angle: f32) -> Result<(), JsError> {
        let _ = angle;
        match self.absent {}
    }
}

impl SvgTransform {
    /// `SVGTransform.SVG_TRANSFORM_UNKNOWN`.
    pub const SVG_TRANSFORM_UNKNOWN: u16 = 0;

    /// `SVGTransform.SVG_TRANSFORM_MATRIX`.
    pub const SVG_TRANSFORM_MATRIX: u16 = 1;

    /// `SVGTransform.SVG_TRANSFORM_TRANSLATE`.
    pub const SVG_TRANSFORM_TRANSLATE: u16 = 2;

    /// `SVGTransform.SVG_TRANSFORM_SCALE`.
    pub const SVG_TRANSFORM_SCALE: u16 = 3;

    /// `SVGTransform.SVG_TRANSFORM_ROTATE`.
    pub const SVG_TRANSFORM_ROTATE: u16 = 4;

    /// `SVGTransform.SVG_TRANSFORM_SKEWX`.
    pub const SVG_TRANSFORM_SKEWX: u16 = 5;

    /// `SVGTransform.SVG_TRANSFORM_SKEWY`.
    pub const SVG_TRANSFORM_SKEWY: u16 = 6;
}

/// `SVGTransformList`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGTransformList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGTransformList"))]
pub struct SvgTransformList {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SvgTransformList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgTransformList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgTransformList {}

impl Handle for SvgTransformList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgTransformList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGTransformList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
