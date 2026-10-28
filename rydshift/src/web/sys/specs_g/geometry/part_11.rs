// What `geometry` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl DomMatrix {
    /// `DOMMatrix.m34`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m34"))]
    pub fn m_34(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrix.m34`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "m34"))]
    pub fn set_m_34(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `DOMMatrix.m41`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m41"))]
    pub fn m_41(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrix.m41`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "m41"))]
    pub fn set_m_41(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `DOMMatrix.m42`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m42"))]
    pub fn m_42(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrix.m42`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "m42"))]
    pub fn set_m_42(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `DOMMatrix.m43`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m43"))]
    pub fn m_43(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrix.m43`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "m43"))]
    pub fn set_m_43(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `DOMMatrix.m44`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m44"))]
    pub fn m_44(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrix.m44`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "m44"))]
    pub fn set_m_44(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl DomMatrix {
    /// `DOMMatrix.multiplySelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "multiplySelf"))]
    pub fn multiply_self(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `DOMMatrix.multiplySelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "multiplySelf"))]
    pub fn multiply_self_with_other(&self, other: &DomMatrixInit) -> DomMatrix {
        let _ = other;
        match self.absent {}
    }

    /// `DOMMatrix.preMultiplySelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "preMultiplySelf"))]
    pub fn pre_multiply_self(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `DOMMatrix.preMultiplySelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "preMultiplySelf"))]
    pub fn pre_multiply_self_with_other(&self, other: &DomMatrixInit) -> DomMatrix {
        let _ = other;
        match self.absent {}
    }

    /// `DOMMatrix.translateSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "translateSelf"))]
    pub fn translate_self(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `DOMMatrix.translateSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "translateSelf"))]
    pub fn translate_self_with_tx(&self, tx: f64) -> DomMatrix {
        let _ = tx;
        match self.absent {}
    }

    /// `DOMMatrix.translateSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "translateSelf"))]
    pub fn translate_self_with_tx_and_ty(&self, tx: f64, ty: f64) -> DomMatrix {
        let _ = (tx, ty);
        match self.absent {}
    }

    /// `DOMMatrix.translateSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "translateSelf"))]
    pub fn translate_self_with_tx_and_ty_and_tz(&self, tx: f64, ty: f64, tz: f64) -> DomMatrix {
        let _ = (tx, ty, tz);
        match self.absent {}
    }

    /// `DOMMatrix.scaleSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scaleSelf"))]
    pub fn scale_self(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `DOMMatrix.scaleSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scaleSelf"))]
    pub fn scale_self_with_scale_x(&self, scale_x: f64) -> DomMatrix {
        let _ = scale_x;
        match self.absent {}
    }
}
