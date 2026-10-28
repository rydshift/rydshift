// What `geometry` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl DomRectReadOnly {
    /// `new DOMRectReadOnly(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMRectReadOnly"))]
    pub fn new(scope: &Global) -> DomRectReadOnly {
        match scope.absent {}
    }

    /// `new DOMRectReadOnly(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMRectReadOnly"))]
    pub fn new_with_x(scope: &Global, x: f64) -> DomRectReadOnly {
        let _ = x;
        match scope.absent {}
    }

    /// `new DOMRectReadOnly(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMRectReadOnly"))]
    pub fn new_with_x_and_y(scope: &Global, x: f64, y: f64) -> DomRectReadOnly {
        let _ = (x, y);
        match scope.absent {}
    }

    /// `new DOMRectReadOnly(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMRectReadOnly"))]
    pub fn new_with_x_and_y_and_width(
        scope: &Global,
        x: f64,
        y: f64,
        width: f64,
    ) -> DomRectReadOnly {
        let _ = (x, y, width);
        match scope.absent {}
    }

    /// `new DOMRectReadOnly(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMRectReadOnly"))]
    pub fn new_with_x_and_y_and_width_and_height(
        scope: &Global,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    ) -> DomRectReadOnly {
        let _ = (x, y, width, height);
        match scope.absent {}
    }

    /// `DOMRectReadOnly.fromRect`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "DOMRectReadOnly.fromRect")
    )]
    pub fn from_rect(scope: &Global) -> DomRectReadOnly {
        match scope.absent {}
    }

    /// `DOMRectReadOnly.fromRect`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "DOMRectReadOnly.fromRect")
    )]
    pub fn from_rect_with_other(scope: &Global, other: &DomRectInit) -> DomRectReadOnly {
        let _ = other;
        match scope.absent {}
    }

    /// `DOMRectReadOnly.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMRectReadOnly.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMRectReadOnly.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> f64 {
        match self.absent {}
    }
}

impl DomRectReadOnly {
    /// `DOMRectReadOnly.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMRectReadOnly.top`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "top"))]
    pub fn top(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMRectReadOnly.right`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "right"))]
    pub fn right(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMRectReadOnly.bottom`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "bottom"))]
    pub fn bottom(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMRectReadOnly.left`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "left"))]
    pub fn left(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMRectReadOnly.toJSON`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}

/// `DOMRect`: [MDN](https://developer.mozilla.org/docs/Web/API/DOMRect).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DOMRect"))]
pub struct DomRect {
    pub(in crate::web::sys) parent: DomRectReadOnly,
}

impl std::ops::Deref for DomRect {
    type Target = DomRectReadOnly;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &DomRectReadOnly {
        &self.parent
    }
}

impl Clone for DomRect {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DomRect {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DomRect {}

impl Handle for DomRect {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DomRect {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DOMRect"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
