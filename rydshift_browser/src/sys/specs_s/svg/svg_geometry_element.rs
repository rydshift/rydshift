// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGGeometryElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGGeometryElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGGeometryElement"))]
pub struct SvgGeometryElement {
    pub(in crate::sys) parent: SvgGraphicsElement,
}

impl std::ops::Deref for SvgGeometryElement {
    type Target = SvgGraphicsElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgGraphicsElement {
        &self.parent
    }
}

impl Clone for SvgGeometryElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgGeometryElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgGeometryElement {}

impl Handle for SvgGeometryElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgGeometryElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGGeometryElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgGeometryElement {
    /// `SVGGeometryElement.pathLength`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "pathLength"))]
    pub fn path_length(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGGeometryElement.isPointInFill`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "isPointInFill"))]
    pub fn is_point_in_fill(&self) -> bool {
        match self.absent {}
    }

    /// `SVGGeometryElement.isPointInFill`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "isPointInFill"))]
    pub fn is_point_in_fill_with_point(&self, point: &DomPointInit) -> bool {
        let _ = point;
        match self.absent {}
    }

    /// `SVGGeometryElement.isPointInStroke`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "isPointInStroke"))]
    pub fn is_point_in_stroke(&self) -> bool {
        match self.absent {}
    }

    /// `SVGGeometryElement.isPointInStroke`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "isPointInStroke"))]
    pub fn is_point_in_stroke_with_point(&self, point: &DomPointInit) -> bool {
        let _ = point;
        match self.absent {}
    }

    /// `SVGGeometryElement.getTotalLength`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getTotalLength"))]
    pub fn get_total_length(&self) -> f32 {
        match self.absent {}
    }
}

/// `SVGNumber`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGNumber).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGNumber"))]
pub struct SvgNumber {
    pub(in crate::sys) absent: Absent,
}

impl Clone for SvgNumber {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgNumber {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgNumber {}

impl Handle for SvgNumber {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgNumber {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGNumber"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgNumber {
    /// `SVGNumber.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "value"))]
    pub fn value(&self) -> f32 {
        match self.absent {}
    }

    /// `SVGNumber.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "value"))]
    pub fn set_value(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }
}

/// `SVGLength`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGLength).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGLength"))]
pub struct SvgLength {
    pub(in crate::sys) absent: Absent,
}

impl Clone for SvgLength {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgLength {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgLength {}

impl Handle for SvgLength {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgLength {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGLength"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
