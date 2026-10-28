// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgAnimatedEnumeration {
    /// `SVGAnimatedEnumeration.baseVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "baseVal"))]
    pub fn base_val(&self) -> u16 {
        match self.absent {}
    }

    /// `SVGAnimatedEnumeration.baseVal`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "baseVal"))]
    pub fn set_base_val(&self, value: u16) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGAnimatedEnumeration.animVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "animVal"))]
    pub fn anim_val(&self) -> u16 {
        match self.absent {}
    }
}

/// `SVGAnimatedInteger`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGAnimatedInteger).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGAnimatedInteger"))]
pub struct SvgAnimatedInteger {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SvgAnimatedInteger {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgAnimatedInteger {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgAnimatedInteger {}

impl Handle for SvgAnimatedInteger {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgAnimatedInteger {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGAnimatedInteger"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgAnimatedInteger {
    /// `SVGAnimatedInteger.baseVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "baseVal"))]
    pub fn base_val(&self) -> i32 {
        match self.absent {}
    }

    /// `SVGAnimatedInteger.baseVal`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "baseVal"))]
    pub fn set_base_val(&self, value: i32) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGAnimatedInteger.animVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "animVal"))]
    pub fn anim_val(&self) -> i32 {
        match self.absent {}
    }
}

/// `SVGAnimatedNumber`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGAnimatedNumber).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGAnimatedNumber"))]
pub struct SvgAnimatedNumber {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SvgAnimatedNumber {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgAnimatedNumber {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgAnimatedNumber {}

impl Handle for SvgAnimatedNumber {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgAnimatedNumber {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGAnimatedNumber"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgAnimatedNumber {
    /// `SVGAnimatedNumber.baseVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "baseVal"))]
    pub fn base_val(&self) -> f32 {
        match self.absent {}
    }

    /// `SVGAnimatedNumber.baseVal`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "baseVal"))]
    pub fn set_base_val(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGAnimatedNumber.animVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "animVal"))]
    pub fn anim_val(&self) -> f32 {
        match self.absent {}
    }
}

/// `SVGAnimatedLength`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGAnimatedLength).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGAnimatedLength"))]
pub struct SvgAnimatedLength {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SvgAnimatedLength {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgAnimatedLength {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgAnimatedLength {}

impl Handle for SvgAnimatedLength {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgAnimatedLength {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGAnimatedLength"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgAnimatedLength {
    /// `SVGAnimatedLength.baseVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "baseVal"))]
    pub fn base_val(&self) -> SvgLength {
        match self.absent {}
    }

    /// `SVGAnimatedLength.animVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "animVal"))]
    pub fn anim_val(&self) -> SvgLength {
        match self.absent {}
    }
}
