// What `geometry` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl DomPoint {
    /// `new DOMPoint(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMPoint", throws))]
    pub fn new(scope: &Global) -> Result<DomPoint, JsError> {
        match scope.absent {}
    }

    /// `new DOMPoint(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMPoint", throws))]
    pub fn new_with_x(scope: &Global, x: f64) -> Result<DomPoint, JsError> {
        let _ = x;
        match scope.absent {}
    }

    /// `new DOMPoint(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMPoint", throws))]
    pub fn new_with_x_and_y(scope: &Global, x: f64, y: f64) -> Result<DomPoint, JsError> {
        let _ = (x, y);
        match scope.absent {}
    }

    /// `new DOMPoint(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMPoint", throws))]
    pub fn new_with_x_and_y_and_z(
        scope: &Global,
        x: f64,
        y: f64,
        z: f64,
    ) -> Result<DomPoint, JsError> {
        let _ = (x, y, z);
        match scope.absent {}
    }

    /// `new DOMPoint(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMPoint", throws))]
    pub fn new_with_x_and_y_and_z_and_w(
        scope: &Global,
        x: f64,
        y: f64,
        z: f64,
        w: f64,
    ) -> Result<DomPoint, JsError> {
        let _ = (x, y, z, w);
        match scope.absent {}
    }

    /// `DOMPoint.fromPoint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "DOMPoint.fromPoint"))]
    pub fn from_point(scope: &Global) -> DomPoint {
        match scope.absent {}
    }

    /// `DOMPoint.fromPoint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "DOMPoint.fromPoint"))]
    pub fn from_point_with_other(scope: &Global, other: &DomPointInit) -> DomPoint {
        let _ = other;
        match scope.absent {}
    }

    /// `DOMPoint.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMPoint.x`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "x"))]
    pub fn set_x(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `DOMPoint.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> f64 {
        match self.absent {}
    }
}

impl DomPoint {
    /// `DOMPoint.y`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "y"))]
    pub fn set_y(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `DOMPoint.z`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "z"))]
    pub fn z(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMPoint.z`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "z"))]
    pub fn set_z(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `DOMPoint.w`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "w"))]
    pub fn w(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMPoint.w`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "w"))]
    pub fn set_w(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

/// `DOMRectReadOnly`: [MDN](https://developer.mozilla.org/docs/Web/API/DOMRectReadOnly).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DOMRectReadOnly"))]
pub struct DomRectReadOnly {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for DomRectReadOnly {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DomRectReadOnly {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DomRectReadOnly {}

impl Handle for DomRectReadOnly {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DomRectReadOnly {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DOMRectReadOnly"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
