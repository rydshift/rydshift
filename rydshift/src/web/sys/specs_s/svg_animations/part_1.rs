// What `svg-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgAnimationElement {
    /// `SVGAnimationElement.targetElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "targetElement"))]
    pub fn target_element(&self) -> Option<SvgElement> {
        match self.absent {}
    }

    /// `SVGAnimationElement.getStartTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getStartTime", throws))]
    pub fn get_start_time(&self) -> Result<f32, JsError> {
        match self.absent {}
    }

    /// `SVGAnimationElement.getCurrentTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getCurrentTime"))]
    pub fn get_current_time(&self) -> f32 {
        match self.absent {}
    }

    /// `SVGAnimationElement.getSimpleDuration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getSimpleDuration", throws))]
    pub fn get_simple_duration(&self) -> Result<f32, JsError> {
        match self.absent {}
    }

    /// `SVGAnimationElement.beginElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "beginElement", throws))]
    pub fn begin_element(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `SVGAnimationElement.beginElementAt`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "beginElementAt", throws))]
    pub fn begin_element_at(&self, offset: f32) -> Result<(), JsError> {
        let _ = offset;
        match self.absent {}
    }

    /// `SVGAnimationElement.endElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "endElement", throws))]
    pub fn end_element(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `SVGAnimationElement.endElementAt`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "endElementAt", throws))]
    pub fn end_element_at(&self, offset: f32) -> Result<(), JsError> {
        let _ = offset;
        match self.absent {}
    }
}

/// `SVGAnimateElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGAnimateElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGAnimateElement"))]
pub struct SvgAnimateElement {
    pub(in crate::web::sys) parent: SvgAnimationElement,
}

impl std::ops::Deref for SvgAnimateElement {
    type Target = SvgAnimationElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgAnimationElement {
        &self.parent
    }
}

impl Clone for SvgAnimateElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgAnimateElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgAnimateElement {}

impl Handle for SvgAnimateElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgAnimateElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGAnimateElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `SVGSetElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGSetElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGSetElement"))]
pub struct SvgSetElement {
    pub(in crate::web::sys) parent: SvgAnimationElement,
}

impl std::ops::Deref for SvgSetElement {
    type Target = SvgAnimationElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgAnimationElement {
        &self.parent
    }
}

impl Clone for SvgSetElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgSetElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgSetElement {}

impl Handle for SvgSetElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgSetElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGSetElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `SVGAnimateMotionElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGAnimateMotionElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGAnimateMotionElement"))]
pub struct SvgAnimateMotionElement {
    pub(in crate::web::sys) parent: SvgAnimationElement,
}

impl std::ops::Deref for SvgAnimateMotionElement {
    type Target = SvgAnimationElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgAnimationElement {
        &self.parent
    }
}

impl Clone for SvgAnimateMotionElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgAnimateMotionElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgAnimateMotionElement {}

impl Handle for SvgAnimateMotionElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgAnimateMotionElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGAnimateMotionElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
