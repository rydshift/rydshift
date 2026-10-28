// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgPreserveAspectRatio {
    /// `SVGPreserveAspectRatio.align`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "align"))]
    pub fn align(&self) -> u16 {
        match self.absent {}
    }

    /// `SVGPreserveAspectRatio.align`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "align"))]
    pub fn set_align(&self, value: u16) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGPreserveAspectRatio.meetOrSlice`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "meetOrSlice"))]
    pub fn meet_or_slice(&self) -> u16 {
        match self.absent {}
    }

    /// `SVGPreserveAspectRatio.meetOrSlice`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "meetOrSlice"))]
    pub fn set_meet_or_slice(&self, value: u16) {
        let _ = value;
        match self.absent {}
    }
}

impl SvgPreserveAspectRatio {
    /// `SVGPreserveAspectRatio.SVG_PRESERVEASPECTRATIO_UNKNOWN`.
    pub const SVG_PRESERVEASPECTRATIO_UNKNOWN: u16 = 0;

    /// `SVGPreserveAspectRatio.SVG_PRESERVEASPECTRATIO_NONE`.
    pub const SVG_PRESERVEASPECTRATIO_NONE: u16 = 1;

    /// `SVGPreserveAspectRatio.SVG_PRESERVEASPECTRATIO_XMINYMIN`.
    pub const SVG_PRESERVEASPECTRATIO_XMINYMIN: u16 = 2;

    /// `SVGPreserveAspectRatio.SVG_PRESERVEASPECTRATIO_XMIDYMIN`.
    pub const SVG_PRESERVEASPECTRATIO_XMIDYMIN: u16 = 3;

    /// `SVGPreserveAspectRatio.SVG_PRESERVEASPECTRATIO_XMAXYMIN`.
    pub const SVG_PRESERVEASPECTRATIO_XMAXYMIN: u16 = 4;

    /// `SVGPreserveAspectRatio.SVG_PRESERVEASPECTRATIO_XMINYMID`.
    pub const SVG_PRESERVEASPECTRATIO_XMINYMID: u16 = 5;

    /// `SVGPreserveAspectRatio.SVG_PRESERVEASPECTRATIO_XMIDYMID`.
    pub const SVG_PRESERVEASPECTRATIO_XMIDYMID: u16 = 6;

    /// `SVGPreserveAspectRatio.SVG_PRESERVEASPECTRATIO_XMAXYMID`.
    pub const SVG_PRESERVEASPECTRATIO_XMAXYMID: u16 = 7;

    /// `SVGPreserveAspectRatio.SVG_PRESERVEASPECTRATIO_XMINYMAX`.
    pub const SVG_PRESERVEASPECTRATIO_XMINYMAX: u16 = 8;

    /// `SVGPreserveAspectRatio.SVG_PRESERVEASPECTRATIO_XMIDYMAX`.
    pub const SVG_PRESERVEASPECTRATIO_XMIDYMAX: u16 = 9;

    /// `SVGPreserveAspectRatio.SVG_PRESERVEASPECTRATIO_XMAXYMAX`.
    pub const SVG_PRESERVEASPECTRATIO_XMAXYMAX: u16 = 10;

    /// `SVGPreserveAspectRatio.SVG_MEETORSLICE_UNKNOWN`.
    pub const SVG_MEETORSLICE_UNKNOWN: u16 = 0;

    /// `SVGPreserveAspectRatio.SVG_MEETORSLICE_MEET`.
    pub const SVG_MEETORSLICE_MEET: u16 = 1;

    /// `SVGPreserveAspectRatio.SVG_MEETORSLICE_SLICE`.
    pub const SVG_MEETORSLICE_SLICE: u16 = 2;
}

/// `SVGAnimatedPreserveAspectRatio`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGAnimatedPreserveAspectRatio).
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "SVGAnimatedPreserveAspectRatio")
)]
pub struct SvgAnimatedPreserveAspectRatio {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SvgAnimatedPreserveAspectRatio {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgAnimatedPreserveAspectRatio {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgAnimatedPreserveAspectRatio {}

impl Handle for SvgAnimatedPreserveAspectRatio {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgAnimatedPreserveAspectRatio {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "SVGAnimatedPreserveAspectRatio")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgAnimatedPreserveAspectRatio {
    /// `SVGAnimatedPreserveAspectRatio.baseVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "baseVal"))]
    pub fn base_val(&self) -> SvgPreserveAspectRatio {
        match self.absent {}
    }

    /// `SVGAnimatedPreserveAspectRatio.animVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "animVal"))]
    pub fn anim_val(&self) -> SvgPreserveAspectRatio {
        match self.absent {}
    }
}

/// `SVGRectElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGRectElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGRectElement"))]
pub struct SvgRectElement {
    pub(in crate::web::sys) parent: SvgGeometryElement,
}

impl std::ops::Deref for SvgRectElement {
    type Target = SvgGeometryElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgGeometryElement {
        &self.parent
    }
}

impl Clone for SvgRectElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgRectElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgRectElement {}

impl Handle for SvgRectElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgRectElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGRectElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
