// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGAnimatedAngle`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGAnimatedAngle).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGAnimatedAngle"))]
pub struct SvgAnimatedAngle {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SvgAnimatedAngle {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgAnimatedAngle {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgAnimatedAngle {}

impl Handle for SvgAnimatedAngle {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgAnimatedAngle {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGAnimatedAngle"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgAnimatedAngle {
    /// `SVGAnimatedAngle.baseVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "baseVal"))]
    pub fn base_val(&self) -> SvgAngle {
        match self.absent {}
    }

    /// `SVGAnimatedAngle.animVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "animVal"))]
    pub fn anim_val(&self) -> SvgAngle {
        match self.absent {}
    }
}

/// `SVGAnimatedString`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGAnimatedString).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGAnimatedString"))]
pub struct SvgAnimatedString {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SvgAnimatedString {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgAnimatedString {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgAnimatedString {}

impl Handle for SvgAnimatedString {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgAnimatedString {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGAnimatedString"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgAnimatedString {
    /// `SVGAnimatedString.baseVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "baseVal"))]
    pub fn base_val(&self) -> StringOrTrustedScriptUrl {
        match self.absent {}
    }

    /// `SVGAnimatedString.baseVal`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "baseVal"))]
    pub fn set_base_val(&self, value: StringOrTrustedScriptUrl) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGAnimatedString.animVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "animVal"))]
    pub fn anim_val(&self) -> String {
        match self.absent {}
    }
}

/// `SVGAnimatedRect`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGAnimatedRect).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGAnimatedRect"))]
pub struct SvgAnimatedRect {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SvgAnimatedRect {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgAnimatedRect {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgAnimatedRect {}

impl Handle for SvgAnimatedRect {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgAnimatedRect {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGAnimatedRect"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `SVGAnimatedNumberList`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGAnimatedNumberList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGAnimatedNumberList"))]
pub struct SvgAnimatedNumberList {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SvgAnimatedNumberList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgAnimatedNumberList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgAnimatedNumberList {}

impl Handle for SvgAnimatedNumberList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgAnimatedNumberList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGAnimatedNumberList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgAnimatedNumberList {
    /// `SVGAnimatedNumberList.baseVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "baseVal"))]
    pub fn base_val(&self) -> SvgNumberList {
        match self.absent {}
    }

    /// `SVGAnimatedNumberList.animVal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "animVal"))]
    pub fn anim_val(&self) -> SvgNumberList {
        match self.absent {}
    }
}
