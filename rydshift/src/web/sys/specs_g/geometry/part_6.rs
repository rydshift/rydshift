// What `geometry` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl DomMatrixReadOnly {
    /// `DOMMatrixReadOnly.m31`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m31"))]
    pub fn m_31(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.m32`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m32"))]
    pub fn m_32(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.m33`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m33"))]
    pub fn m_33(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.m34`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m34"))]
    pub fn m_34(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.m41`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m41"))]
    pub fn m_41(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.m42`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m42"))]
    pub fn m_42(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.m43`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m43"))]
    pub fn m_43(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.m44`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m44"))]
    pub fn m_44(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.is2D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "is2D"))]
    pub fn is_2_d(&self) -> bool {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.isIdentity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isIdentity"))]
    pub fn is_identity(&self) -> bool {
        match self.absent {}
    }
}

impl DomMatrixReadOnly {
    /// `DOMMatrixReadOnly.translate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "translate"))]
    pub fn translate(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.translate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "translate"))]
    pub fn translate_with_tx(&self, tx: f64) -> DomMatrix {
        let _ = tx;
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.translate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "translate"))]
    pub fn translate_with_tx_and_ty(&self, tx: f64, ty: f64) -> DomMatrix {
        let _ = (tx, ty);
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.translate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "translate"))]
    pub fn translate_with_tx_and_ty_and_tz(&self, tx: f64, ty: f64, tz: f64) -> DomMatrix {
        let _ = (tx, ty, tz);
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.scale`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scale"))]
    pub fn scale(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.scale`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scale"))]
    pub fn scale_with_scale_x(&self, scale_x: f64) -> DomMatrix {
        let _ = scale_x;
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.scale`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scale"))]
    pub fn scale_with_scale_x_and_scale_y(&self, scale_x: f64, scale_y: f64) -> DomMatrix {
        let _ = (scale_x, scale_y);
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.scale`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scale"))]
    pub fn scale_with_scale_x_and_scale_y_and_scale_z(
        &self,
        scale_x: f64,
        scale_y: f64,
        scale_z: f64,
    ) -> DomMatrix {
        let _ = (scale_x, scale_y, scale_z);
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.scale`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scale"))]
    pub fn scale_with_scale_x_and_scale_y_and_scale_z_and_origin_x(
        &self,
        scale_x: f64,
        scale_y: f64,
        scale_z: f64,
        origin_x: f64,
    ) -> DomMatrix {
        let _ = (scale_x, scale_y, scale_z, origin_x);
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.scale`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scale"))]
    pub fn scale_with_scale_x_and_scale_y_and_scale_z_and_origin_x_and_origin_y(
        &self,
        scale_x: f64,
        scale_y: f64,
        scale_z: f64,
        origin_x: f64,
        origin_y: f64,
    ) -> DomMatrix {
        let _ = (scale_x, scale_y, scale_z, origin_x, origin_y);
        match self.absent {}
    }
}
