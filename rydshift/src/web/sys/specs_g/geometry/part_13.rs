// What `geometry` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl DomMatrix {
    /// `DOMMatrix.rotateAxisAngleSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotateAxisAngleSelf"))]
    pub fn rotate_axis_angle_self_with_x_and_y_and_z(&self, x: f64, y: f64, z: f64) -> DomMatrix {
        let _ = (x, y, z);
        match self.absent {}
    }

    /// `DOMMatrix.rotateAxisAngleSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotateAxisAngleSelf"))]
    pub fn rotate_axis_angle_self_with_x_and_y_and_z_and_angle(
        &self,
        x: f64,
        y: f64,
        z: f64,
        angle: f64,
    ) -> DomMatrix {
        let _ = (x, y, z, angle);
        match self.absent {}
    }

    /// `DOMMatrix.skewXSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "skewXSelf"))]
    pub fn skew_x_self(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `DOMMatrix.skewXSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "skewXSelf"))]
    pub fn skew_x_self_with_sx(&self, sx: f64) -> DomMatrix {
        let _ = sx;
        match self.absent {}
    }

    /// `DOMMatrix.skewYSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "skewYSelf"))]
    pub fn skew_y_self(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `DOMMatrix.skewYSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "skewYSelf"))]
    pub fn skew_y_self_with_sy(&self, sy: f64) -> DomMatrix {
        let _ = sy;
        match self.absent {}
    }

    /// `DOMMatrix.invertSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "invertSelf"))]
    pub fn invert_self(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `DOMMatrix.setMatrixValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setMatrixValue", throws))]
    pub fn set_matrix_value(&self, transform_list: &str) -> Result<DomMatrix, SyntaxError> {
        let _ = transform_list;
        match self.absent {}
    }
}

/// The dictionary `DOMPointInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct DomPointInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "x"))]
    pub x: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "y"))]
    pub y: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "z"))]
    pub z: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "w"))]
    pub w: Option<f64>,
}

/// The dictionary `DOMMatrix2DInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct DomMatrix2DInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "a"))]
    pub a: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "b"))]
    pub b: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "c"))]
    pub c: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "d"))]
    pub d: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "e"))]
    pub e: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "f"))]
    pub f: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m11"))]
    pub m_11: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m12"))]
    pub m_12: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m21"))]
    pub m_21: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m22"))]
    pub m_22: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m41"))]
    pub m_41: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m42"))]
    pub m_42: Option<f64>,
}

/// The dictionary `DOMMatrixInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct DomMatrixInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "a"))]
    pub a: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "b"))]
    pub b: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "c"))]
    pub c: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "d"))]
    pub d: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "e"))]
    pub e: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "f"))]
    pub f: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m11"))]
    pub m_11: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m12"))]
    pub m_12: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m21"))]
    pub m_21: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m22"))]
    pub m_22: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m41"))]
    pub m_41: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m42"))]
    pub m_42: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m13"))]
    pub m_13: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m14"))]
    pub m_14: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m23"))]
    pub m_23: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m24"))]
    pub m_24: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m31"))]
    pub m_31: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m32"))]
    pub m_32: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m33"))]
    pub m_33: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m34"))]
    pub m_34: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m43"))]
    pub m_43: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "m44"))]
    pub m_44: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "is2D"))]
    pub is_2_d: Option<bool>,
}

/// The dictionary `DOMRectInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct DomRectInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "x"))]
    pub x: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "y"))]
    pub y: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "width"))]
    pub width: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "height"))]
    pub height: Option<f64>,
}

/// The dictionary `DOMQuadInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct DomQuadInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "p1"))]
    pub p_1: Option<DomPointInit>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "p2"))]
    pub p_2: Option<DomPointInit>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "p3"))]
    pub p_3: Option<DomPointInit>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "p4"))]
    pub p_4: Option<DomPointInit>,
}
