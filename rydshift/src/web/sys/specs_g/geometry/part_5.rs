// What `geometry` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl DomMatrixReadOnly {
    /// `new DOMMatrixReadOnly(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "DOMMatrixReadOnly", throws)
    )]
    pub fn new(scope: &Global) -> Result<DomMatrixReadOnly, DomMatrixReadOnlyConstructorError> {
        match scope.absent {}
    }

    /// `new DOMMatrixReadOnly(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "DOMMatrixReadOnly", throws)
    )]
    pub fn new_with_init(
        scope: &Global,
        init: StringOrUnrestrictedDoubleSequence,
    ) -> Result<DomMatrixReadOnly, DomMatrixReadOnlyConstructorError> {
        let _ = init;
        match scope.absent {}
    }

    /// `DOMMatrixReadOnly.fromMatrix`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "DOMMatrixReadOnly.fromMatrix")
    )]
    pub fn from_matrix(scope: &Global) -> DomMatrixReadOnly {
        match scope.absent {}
    }

    /// `DOMMatrixReadOnly.fromMatrix`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "DOMMatrixReadOnly.fromMatrix")
    )]
    pub fn from_matrix_with_other(scope: &Global, other: &DomMatrixInit) -> DomMatrixReadOnly {
        let _ = other;
        match scope.absent {}
    }

    /// `DOMMatrixReadOnly.fromFloat32Array`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "DOMMatrixReadOnly.fromFloat32Array", throws)
    )]
    pub fn from_float_32_array(
        scope: &Global,
        array_32: &JsValue,
    ) -> Result<DomMatrixReadOnly, TypeError> {
        let _ = array_32;
        match scope.absent {}
    }

    /// `DOMMatrixReadOnly.fromFloat64Array`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "DOMMatrixReadOnly.fromFloat64Array", throws)
    )]
    pub fn from_float_64_array(
        scope: &Global,
        array_64: &JsValue,
    ) -> Result<DomMatrixReadOnly, TypeError> {
        let _ = array_64;
        match scope.absent {}
    }

    /// `DOMMatrixReadOnly.a`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "a"))]
    pub fn a(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.b`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "b"))]
    pub fn b(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.c`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "c"))]
    pub fn c(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.d`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "d"))]
    pub fn d(&self) -> f64 {
        match self.absent {}
    }
}

impl DomMatrixReadOnly {
    /// `DOMMatrixReadOnly.e`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "e"))]
    pub fn e(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.f`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "f"))]
    pub fn f(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.m11`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m11"))]
    pub fn m_11(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.m12`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m12"))]
    pub fn m_12(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.m13`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m13"))]
    pub fn m_13(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.m14`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m14"))]
    pub fn m_14(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.m21`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m21"))]
    pub fn m_21(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.m22`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m22"))]
    pub fn m_22(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.m23`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m23"))]
    pub fn m_23(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.m24`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "m24"))]
    pub fn m_24(&self) -> f64 {
        match self.absent {}
    }
}
