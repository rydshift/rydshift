// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Path2D`: [MDN](https://developer.mozilla.org/docs/Web/API/Path2D).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Path2D"))]
pub struct Path2D {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Path2D {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Path2D {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Path2D {}

impl Handle for Path2D {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Path2D {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Path2D"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// The arguments of `Path2D::ellipse`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct Path2DEllipseArguments {
    pub x: f64,
    pub y: f64,
    pub radius_x: f64,
    pub radius_y: f64,
    pub rotation: f64,
    pub start_angle: f64,
    pub end_angle: f64,
}

/// The arguments of `Path2D::ellipse_with_counterclockwise`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct Path2DEllipseCounterclockwiseArguments {
    pub x: f64,
    pub y: f64,
    pub radius_x: f64,
    pub radius_y: f64,
    pub rotation: f64,
    pub start_angle: f64,
    pub end_angle: f64,
    pub counterclockwise: bool,
}

impl Path2D {
    /// `new Path2D(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Path2D"))]
    pub fn new(scope: &Global) -> Path2D {
        match scope.absent {}
    }

    /// `new Path2D(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Path2D"))]
    pub fn new_with_path(scope: &Global, path: Path2DOrString) -> Path2D {
        let _ = path;
        match scope.absent {}
    }

    /// `Path2D.addPath`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addPath"))]
    pub fn add_path(&self, path: &Path2D) {
        let _ = path;
        match self.absent {}
    }

    /// `Path2D.addPath`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addPath"))]
    pub fn add_path_with_transform(&self, path: &Path2D, transform: &DomMatrix2DInit) {
        let _ = (path, transform);
        match self.absent {}
    }

    /// `Path2D.closePath`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "closePath"))]
    pub fn close_path(&self) {
        match self.absent {}
    }

    /// `Path2D.moveTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "moveTo"))]
    pub fn move_to(&self, x: f64, y: f64) {
        let _ = (x, y);
        match self.absent {}
    }

    /// `Path2D.lineTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "lineTo"))]
    pub fn line_to(&self, x: f64, y: f64) {
        let _ = (x, y);
        match self.absent {}
    }

    /// `Path2D.quadraticCurveTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "quadraticCurveTo"))]
    pub fn quadratic_curve_to(&self, cpx: f64, cpy: f64, x: f64, y: f64) {
        let _ = (cpx, cpy, x, y);
        match self.absent {}
    }

    /// `Path2D.bezierCurveTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bezierCurveTo"))]
    pub fn bezier_curve_to(
        &self,
        cp_1_x: f64,
        cp_1_y: f64,
        cp_2_x: f64,
        cp_2_y: f64,
        x: f64,
        y: f64,
    ) {
        let _ = (cp_1_x, cp_1_y, cp_2_x, cp_2_y, x, y);
        match self.absent {}
    }

    /// `Path2D.arcTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "arcTo", throws))]
    pub fn arc_to(
        &self,
        x_1: f64,
        y_1: f64,
        x_2: f64,
        y_2: f64,
        radius: f64,
    ) -> Result<(), IndexSizeError> {
        let _ = (x_1, y_1, x_2, y_2, radius);
        match self.absent {}
    }
}
