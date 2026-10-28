// What `geometry` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl DomMatrix {
    /// `new DOMMatrix(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMMatrix", throws))]
    pub fn new(scope: &Global) -> Result<DomMatrix, JsError> {
        match scope.absent {}
    }

    /// `new DOMMatrix(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMMatrix", throws))]
    pub fn new_with_init(
        scope: &Global,
        init: StringOrUnrestrictedDoubleSequence,
    ) -> Result<DomMatrix, JsError> {
        let _ = init;
        match scope.absent {}
    }

    /// `DOMMatrix.fromMatrix`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "DOMMatrix.fromMatrix"))]
    pub fn from_matrix(scope: &Global) -> DomMatrix {
        match scope.absent {}
    }

    /// `DOMMatrix.fromMatrix`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "DOMMatrix.fromMatrix"))]
    pub fn from_matrix_with_other(scope: &Global, other: &DomMatrixInit) -> DomMatrix {
        let _ = other;
        match scope.absent {}
    }

    /// `DOMMatrix.fromFloat32Array`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "DOMMatrix.fromFloat32Array")
    )]
    pub fn from_float_32_array(scope: &Global, array_32: &JsValue) -> DomMatrix {
        let _ = array_32;
        match scope.absent {}
    }

    /// `DOMMatrix.fromFloat64Array`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "DOMMatrix.fromFloat64Array")
    )]
    pub fn from_float_64_array(scope: &Global, array_64: &JsValue) -> DomMatrix {
        let _ = array_64;
        match scope.absent {}
    }

    /// `DOMMatrix.a`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "a"))]
    pub fn a(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrix.a`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "a"))]
    pub fn set_a(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `DOMMatrix.b`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "b"))]
    pub fn b(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrix.b`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "b"))]
    pub fn set_b(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl DomMatrix {
    /// `DOMMatrix.c`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "c"))]
    pub fn c(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrix.c`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "c"))]
    pub fn set_c(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `DOMMatrix.d`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "d"))]
    pub fn d(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrix.d`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "d"))]
    pub fn set_d(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `DOMMatrix.e`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "e"))]
    pub fn e(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrix.e`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "e"))]
    pub fn set_e(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `DOMMatrix.f`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "f"))]
    pub fn f(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrix.f`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "f"))]
    pub fn set_f(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `DOMMatrix.m11`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m11"))]
    pub fn m_11(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrix.m11`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "m11"))]
    pub fn set_m_11(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}
