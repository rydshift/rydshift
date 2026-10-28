// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGAnimatedLengthList`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGAnimatedLengthList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGAnimatedLengthList"))]
pub struct SvgAnimatedLengthList {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SvgAnimatedLengthList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgAnimatedLengthList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgAnimatedLengthList {}

impl Handle for SvgAnimatedLengthList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgAnimatedLengthList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGAnimatedLengthList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgAnimatedLengthList {
    /// `SVGAnimatedLengthList.baseVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "baseVal"))]
    pub fn base_val(&self) -> SvgLengthList {
        match self.absent {}
    }

    /// `SVGAnimatedLengthList.animVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "animVal"))]
    pub fn anim_val(&self) -> SvgLengthList {
        match self.absent {}
    }
}

/// `SVGUnitTypes`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGUnitTypes).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGUnitTypes"))]
pub struct SvgUnitTypes {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SvgUnitTypes {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgUnitTypes {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgUnitTypes {}

impl Handle for SvgUnitTypes {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgUnitTypes {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGUnitTypes"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgUnitTypes {
    /// `SVGUnitTypes.SVG_UNIT_TYPE_UNKNOWN`.
    pub const SVG_UNIT_TYPE_UNKNOWN: u16 = 0;

    /// `SVGUnitTypes.SVG_UNIT_TYPE_USERSPACEONUSE`.
    pub const SVG_UNIT_TYPE_USERSPACEONUSE: u16 = 1;

    /// `SVGUnitTypes.SVG_UNIT_TYPE_OBJECTBOUNDINGBOX`.
    pub const SVG_UNIT_TYPE_OBJECTBOUNDINGBOX: u16 = 2;
}

/// `SVGSVGElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGSVGElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGSVGElement"))]
pub struct SvgsvgElement {
    pub(in crate::web::sys) parent: SvgGraphicsElement,
}

impl std::ops::Deref for SvgsvgElement {
    type Target = SvgGraphicsElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgGraphicsElement {
        &self.parent
    }
}

impl Clone for SvgsvgElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgsvgElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgsvgElement {}

impl Handle for SvgsvgElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgsvgElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGSVGElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
