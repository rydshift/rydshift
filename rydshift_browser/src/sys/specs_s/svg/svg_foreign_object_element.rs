// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGForeignObjectElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGForeignObjectElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGForeignObjectElement"))]
pub struct SvgForeignObjectElement {
    pub(in crate::sys) parent: SvgGraphicsElement,
}

impl std::ops::Deref for SvgForeignObjectElement {
    type Target = SvgGraphicsElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgGraphicsElement {
        &self.parent
    }
}

impl Clone for SvgForeignObjectElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgForeignObjectElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgForeignObjectElement {}

impl Handle for SvgForeignObjectElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgForeignObjectElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGForeignObjectElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgForeignObjectElement {
    /// `SVGForeignObjectElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGForeignObjectElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGForeignObjectElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGForeignObjectElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }
}

/// `SVGMarkerElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGMarkerElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGMarkerElement"))]
pub struct SvgMarkerElement {
    pub(in crate::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgMarkerElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgMarkerElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgMarkerElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgMarkerElement {}

impl Handle for SvgMarkerElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgMarkerElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGMarkerElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgMarkerElement {
    /// `SVGMarkerElement.refX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "refX"))]
    pub fn ref_x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGMarkerElement.refY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "refY"))]
    pub fn ref_y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGMarkerElement.markerUnits`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "markerUnits"))]
    pub fn marker_units(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGMarkerElement.markerWidth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "markerWidth"))]
    pub fn marker_width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGMarkerElement.markerHeight`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "markerHeight"))]
    pub fn marker_height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGMarkerElement.orientType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "orientType"))]
    pub fn orient_type(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGMarkerElement.orientAngle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "orientAngle"))]
    pub fn orient_angle(&self) -> SvgAnimatedAngle {
        match self.absent {}
    }

    /// `SVGMarkerElement.orient`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.SVGMarkerElement.orient`).
    #[cfg_attr(rydshift, rydshift::host(getter = "orient"))]
    pub fn orient(&self, feature: crate::features::SvgMarkerElementOrient) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGMarkerElement.orient`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.SVGMarkerElement.orient`).
    #[cfg_attr(rydshift, rydshift::host(setter = "orient"))]
    pub fn set_orient(&self, feature: crate::features::SvgMarkerElementOrient, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SVGMarkerElement.setOrientToAuto`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setOrientToAuto"))]
    pub fn set_orient_to_auto(&self) {
        match self.absent {}
    }
}
