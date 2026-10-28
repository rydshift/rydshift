// What `geometry` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl DomRect {
    /// `new DOMRect(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMRect", throws))]
    pub fn new(scope: &Global) -> Result<DomRect, JsError> {
        match scope.absent {}
    }

    /// `new DOMRect(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMRect", throws))]
    pub fn new_with_x(scope: &Global, x: f64) -> Result<DomRect, JsError> {
        let _ = x;
        match scope.absent {}
    }

    /// `new DOMRect(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMRect", throws))]
    pub fn new_with_x_and_y(scope: &Global, x: f64, y: f64) -> Result<DomRect, JsError> {
        let _ = (x, y);
        match scope.absent {}
    }

    /// `new DOMRect(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMRect", throws))]
    pub fn new_with_x_and_y_and_width(
        scope: &Global,
        x: f64,
        y: f64,
        width: f64,
    ) -> Result<DomRect, JsError> {
        let _ = (x, y, width);
        match scope.absent {}
    }

    /// `new DOMRect(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DOMRect", throws))]
    pub fn new_with_x_and_y_and_width_and_height(
        scope: &Global,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    ) -> Result<DomRect, JsError> {
        let _ = (x, y, width, height);
        match scope.absent {}
    }

    /// `DOMRect.fromRect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "DOMRect.fromRect"))]
    pub fn from_rect(scope: &Global) -> DomRect {
        match scope.absent {}
    }

    /// `DOMRect.fromRect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "DOMRect.fromRect"))]
    pub fn from_rect_with_other(scope: &Global, other: &DomRectInit) -> DomRect {
        let _ = other;
        match scope.absent {}
    }

    /// `DOMRect.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMRect.x`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "x"))]
    pub fn set_x(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `DOMRect.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> f64 {
        match self.absent {}
    }
}

impl DomRect {
    /// `DOMRect.y`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "y"))]
    pub fn set_y(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `DOMRect.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMRect.width`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "width"))]
    pub fn set_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `DOMRect.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> f64 {
        match self.absent {}
    }

    /// `DOMRect.height`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "height"))]
    pub fn set_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

/// `DOMRectList`: [MDN](https://developer.mozilla.org/docs/Web/API/DOMRectList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DOMRectList"))]
pub struct DomRectList {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for DomRectList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DomRectList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DomRectList {}

impl Handle for DomRectList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DomRectList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DOMRectList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DomRectList {
    /// `DOMRectList.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `DOMRectList.item`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "item"))]
    pub fn item(&self, index: u32) -> Option<DomRect> {
        let _ = index;
        match self.absent {}
    }
}
