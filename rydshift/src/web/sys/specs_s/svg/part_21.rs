// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgMarkerElement {
    /// `SVGMarkerElement.setOrientToAngle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setOrientToAngle", throws))]
    pub fn set_orient_to_angle(&self, angle: &SvgAngle) -> Result<(), JsError> {
        let _ = angle;
        match self.absent {}
    }

    /// `SVGMarkerElement.viewBox`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "viewBox"))]
    pub fn view_box(&self) -> SvgAnimatedRect {
        match self.absent {}
    }

    /// `SVGMarkerElement.preserveAspectRatio`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "preserveAspectRatio"))]
    pub fn preserve_aspect_ratio(&self) -> SvgAnimatedPreserveAspectRatio {
        match self.absent {}
    }
}

impl SvgMarkerElement {
    /// `SVGMarkerElement.SVG_MARKERUNITS_UNKNOWN`.
    pub const SVG_MARKERUNITS_UNKNOWN: u16 = 0;

    /// `SVGMarkerElement.SVG_MARKERUNITS_USERSPACEONUSE`.
    pub const SVG_MARKERUNITS_USERSPACEONUSE: u16 = 1;

    /// `SVGMarkerElement.SVG_MARKERUNITS_STROKEWIDTH`.
    pub const SVG_MARKERUNITS_STROKEWIDTH: u16 = 2;

    /// `SVGMarkerElement.SVG_MARKER_ORIENT_UNKNOWN`.
    pub const SVG_MARKER_ORIENT_UNKNOWN: u16 = 0;

    /// `SVGMarkerElement.SVG_MARKER_ORIENT_AUTO`.
    pub const SVG_MARKER_ORIENT_AUTO: u16 = 1;

    /// `SVGMarkerElement.SVG_MARKER_ORIENT_ANGLE`.
    pub const SVG_MARKER_ORIENT_ANGLE: u16 = 2;

    /// `SVGMarkerElement.SVG_MARKER_ORIENT_AUTO_START_REVERSE`.
    pub const SVG_MARKER_ORIENT_AUTO_START_REVERSE: u16 = 3;
}

/// `SVGGradientElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGGradientElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGGradientElement"))]
pub struct SvgGradientElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgGradientElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgGradientElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgGradientElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgGradientElement {}

impl Handle for SvgGradientElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgGradientElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGGradientElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgGradientElement {
    /// `SVGGradientElement.gradientUnits`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "gradientUnits"))]
    pub fn gradient_units(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGGradientElement.gradientTransform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "gradientTransform"))]
    pub fn gradient_transform(&self) -> SvgAnimatedTransformList {
        match self.absent {}
    }

    /// `SVGGradientElement.spreadMethod`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "spreadMethod"))]
    pub fn spread_method(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGGradientElement.href`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "href"))]
    pub fn href(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

impl SvgGradientElement {
    /// `SVGGradientElement.SVG_SPREADMETHOD_UNKNOWN`.
    pub const SVG_SPREADMETHOD_UNKNOWN: u16 = 0;

    /// `SVGGradientElement.SVG_SPREADMETHOD_PAD`.
    pub const SVG_SPREADMETHOD_PAD: u16 = 1;

    /// `SVGGradientElement.SVG_SPREADMETHOD_REFLECT`.
    pub const SVG_SPREADMETHOD_REFLECT: u16 = 2;

    /// `SVGGradientElement.SVG_SPREADMETHOD_REPEAT`.
    pub const SVG_SPREADMETHOD_REPEAT: u16 = 3;
}

/// `SVGLinearGradientElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGLinearGradientElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGLinearGradientElement"))]
pub struct SvgLinearGradientElement {
    pub(in crate::web::sys) parent: SvgGradientElement,
}

impl std::ops::Deref for SvgLinearGradientElement {
    type Target = SvgGradientElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgGradientElement {
        &self.parent
    }
}

impl Clone for SvgLinearGradientElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgLinearGradientElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgLinearGradientElement {}

impl Handle for SvgLinearGradientElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgLinearGradientElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGLinearGradientElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
