// What `geometry` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `DOMQuad`: [MDN](https://developer.mozilla.org/docs/Web/API/DOMQuad).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DOMQuad"))]
pub struct DomQuad {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for DomQuad {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DomQuad {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DomQuad {}

impl Handle for DomQuad {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DomQuad {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DOMQuad"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DomQuad {
    /// `new DOMQuad(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMQuad"))]
    pub fn new(scope: &Global) -> DomQuad {
        match scope.absent {}
    }

    /// `new DOMQuad(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMQuad"))]
    pub fn new_with_p_1(scope: &Global, p_1: &DomPointInit) -> DomQuad {
        let _ = p_1;
        match scope.absent {}
    }

    /// `new DOMQuad(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMQuad"))]
    pub fn new_with_p_1_and_p_2(scope: &Global, p_1: &DomPointInit, p_2: &DomPointInit) -> DomQuad {
        let _ = (p_1, p_2);
        match scope.absent {}
    }

    /// `new DOMQuad(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMQuad"))]
    pub fn new_with_p_1_and_p_2_and_p_3(
        scope: &Global,
        p_1: &DomPointInit,
        p_2: &DomPointInit,
        p_3: &DomPointInit,
    ) -> DomQuad {
        let _ = (p_1, p_2, p_3);
        match scope.absent {}
    }

    /// `new DOMQuad(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMQuad"))]
    pub fn new_with_p_1_and_p_2_and_p_3_and_p_4(
        scope: &Global,
        p_1: &DomPointInit,
        p_2: &DomPointInit,
        p_3: &DomPointInit,
        p_4: &DomPointInit,
    ) -> DomQuad {
        let _ = (p_1, p_2, p_3, p_4);
        match scope.absent {}
    }

    /// `DOMQuad.fromRect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "DOMQuad.fromRect"))]
    pub fn from_rect(scope: &Global) -> DomQuad {
        match scope.absent {}
    }

    /// `DOMQuad.fromRect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "DOMQuad.fromRect"))]
    pub fn from_rect_with_other(scope: &Global, other: &DomRectInit) -> DomQuad {
        let _ = other;
        match scope.absent {}
    }

    /// `DOMQuad.fromQuad`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "DOMQuad.fromQuad"))]
    pub fn from_quad(scope: &Global) -> DomQuad {
        match scope.absent {}
    }

    /// `DOMQuad.fromQuad`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "DOMQuad.fromQuad"))]
    pub fn from_quad_with_other(scope: &Global, other: &DomQuadInit) -> DomQuad {
        let _ = other;
        match scope.absent {}
    }

    /// `DOMQuad.p1`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "p1"))]
    pub fn p_1(&self) -> DomPoint {
        match self.absent {}
    }
}

impl DomQuad {
    /// `DOMQuad.p2`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "p2"))]
    pub fn p_2(&self) -> DomPoint {
        match self.absent {}
    }

    /// `DOMQuad.p3`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "p3"))]
    pub fn p_3(&self) -> DomPoint {
        match self.absent {}
    }

    /// `DOMQuad.p4`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "p4"))]
    pub fn p_4(&self) -> DomPoint {
        match self.absent {}
    }

    /// `DOMQuad.getBounds`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getBounds"))]
    pub fn get_bounds(&self) -> DomRect {
        match self.absent {}
    }

    /// `DOMQuad.toJSON`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}

/// `DOMMatrixReadOnly`: [MDN](https://developer.mozilla.org/docs/Web/API/DOMMatrixReadOnly).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DOMMatrixReadOnly"))]
pub struct DomMatrixReadOnly {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for DomMatrixReadOnly {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DomMatrixReadOnly {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DomMatrixReadOnly {}

impl Handle for DomMatrixReadOnly {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DomMatrixReadOnly {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DOMMatrixReadOnly"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
