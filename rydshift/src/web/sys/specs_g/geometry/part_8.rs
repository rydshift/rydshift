// What `geometry` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl DomMatrixReadOnly {
    /// `DOMMatrixReadOnly.rotateAxisAngle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotateAxisAngle"))]
    pub fn rotate_axis_angle_with_x_and_y_and_z_and_angle(
        &self,
        x: f64,
        y: f64,
        z: f64,
        angle: f64,
    ) -> DomMatrix {
        let _ = (x, y, z, angle);
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.skewX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "skewX"))]
    pub fn skew_x(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.skewX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "skewX"))]
    pub fn skew_x_with_sx(&self, sx: f64) -> DomMatrix {
        let _ = sx;
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.skewY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "skewY"))]
    pub fn skew_y(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.skewY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "skewY"))]
    pub fn skew_y_with_sy(&self, sy: f64) -> DomMatrix {
        let _ = sy;
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.multiply`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "multiply"))]
    pub fn multiply(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.multiply`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "multiply"))]
    pub fn multiply_with_other(&self, other: &DomMatrixInit) -> DomMatrix {
        let _ = other;
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.flipX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "flipX"))]
    pub fn flip_x(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.flipY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "flipY"))]
    pub fn flip_y(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.inverse`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "inverse"))]
    pub fn inverse(&self) -> DomMatrix {
        match self.absent {}
    }
}

impl DomMatrixReadOnly {
    /// `DOMMatrixReadOnly.transformPoint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "transformPoint"))]
    pub fn transform_point(&self) -> DomPoint {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.transformPoint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "transformPoint"))]
    pub fn transform_point_with_point(&self, point: &DomPointInit) -> DomPoint {
        let _ = point;
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.toFloat32Array`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toFloat32Array", throws))]
    pub fn to_float_32_array(&self) -> Result<JsValue, JsError> {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.toFloat64Array`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toFloat64Array", throws))]
    pub fn to_float_64_array(&self) -> Result<JsValue, JsError> {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.toJSON`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}

/// `DOMMatrix`: [MDN](https://developer.mozilla.org/docs/Web/API/DOMMatrix).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DOMMatrix"))]
pub struct DomMatrix {
    pub(in crate::web::sys) parent: DomMatrixReadOnly,
}

impl std::ops::Deref for DomMatrix {
    type Target = DomMatrixReadOnly;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &DomMatrixReadOnly {
        &self.parent
    }
}

impl Clone for DomMatrix {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DomMatrix {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DomMatrix {}

impl Handle for DomMatrix {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DomMatrix {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DOMMatrix"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
