// What `geometry` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `DOMPointReadOnly`: [MDN](https://developer.mozilla.org/docs/Web/API/DOMPointReadOnly).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DOMPointReadOnly"))]
pub struct DomPointReadOnly {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for DomPointReadOnly {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DomPointReadOnly {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DomPointReadOnly {}

impl Handle for DomPointReadOnly {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DomPointReadOnly {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DOMPointReadOnly"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DomPointReadOnly {
    /// `new DOMPointReadOnly(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMPointReadOnly"))]
    pub fn new(scope: &Global) -> DomPointReadOnly {
        match scope.absent {}
    }

    /// `new DOMPointReadOnly(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMPointReadOnly"))]
    pub fn new_with_x(scope: &Global, x: f64) -> DomPointReadOnly {
        let _ = x;
        match scope.absent {}
    }

    /// `new DOMPointReadOnly(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMPointReadOnly"))]
    pub fn new_with_x_and_y(scope: &Global, x: f64, y: f64) -> DomPointReadOnly {
        let _ = (x, y);
        match scope.absent {}
    }

    /// `new DOMPointReadOnly(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMPointReadOnly"))]
    pub fn new_with_x_and_y_and_z(scope: &Global, x: f64, y: f64, z: f64) -> DomPointReadOnly {
        let _ = (x, y, z);
        match scope.absent {}
    }

    /// `new DOMPointReadOnly(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMPointReadOnly"))]
    pub fn new_with_x_and_y_and_z_and_w(
        scope: &Global,
        x: f64,
        y: f64,
        z: f64,
        w: f64,
    ) -> DomPointReadOnly {
        let _ = (x, y, z, w);
        match scope.absent {}
    }

    /// `DOMPointReadOnly.fromPoint`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "DOMPointReadOnly.fromPoint")
    )]
    pub fn from_point(scope: &Global) -> DomPointReadOnly {
        match scope.absent {}
    }

    /// `DOMPointReadOnly.fromPoint`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "DOMPointReadOnly.fromPoint")
    )]
    pub fn from_point_with_other(scope: &Global, other: &DomPointInit) -> DomPointReadOnly {
        let _ = other;
        match scope.absent {}
    }

    /// `DOMPointReadOnly.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMPointReadOnly.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMPointReadOnly.z`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "z"))]
    pub fn z(&self) -> f64 {
        match self.absent {}
    }
}

impl DomPointReadOnly {
    /// `DOMPointReadOnly.w`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "w"))]
    pub fn w(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMPointReadOnly.matrixTransform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "matrixTransform"))]
    pub fn matrix_transform(&self) -> DomPoint {
        match self.absent {}
    }

    /// `DOMPointReadOnly.matrixTransform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "matrixTransform"))]
    pub fn matrix_transform_with_matrix(&self, matrix: &DomMatrixInit) -> DomPoint {
        let _ = matrix;
        match self.absent {}
    }

    /// `DOMPointReadOnly.toJSON`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}

/// `DOMPoint`: [MDN](https://developer.mozilla.org/docs/Web/API/DOMPoint).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DOMPoint"))]
pub struct DomPoint {
    pub(in crate::web::sys) parent: DomPointReadOnly,
}

impl std::ops::Deref for DomPoint {
    type Target = DomPointReadOnly;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &DomPointReadOnly {
        &self.parent
    }
}

impl Clone for DomPoint {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DomPoint {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DomPoint {}

impl Handle for DomPoint {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DomPoint {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DOMPoint"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
