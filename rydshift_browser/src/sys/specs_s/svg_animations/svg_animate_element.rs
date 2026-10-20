// What `svg-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGAnimateElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGAnimateElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGAnimateElement"))]
pub struct SvgAnimateElement {
    pub(in crate::sys) parent: SvgAnimationElement,
}

impl std::ops::Deref for SvgAnimateElement {
    type Target = SvgAnimationElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgAnimationElement {
        &self.parent
    }
}

impl Clone for SvgAnimateElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgAnimateElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgAnimateElement {}

impl Handle for SvgAnimateElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgAnimateElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGAnimateElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `SVGSetElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGSetElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGSetElement"))]
pub struct SvgSetElement {
    pub(in crate::sys) parent: SvgAnimationElement,
}

impl std::ops::Deref for SvgSetElement {
    type Target = SvgAnimationElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgAnimationElement {
        &self.parent
    }
}

impl Clone for SvgSetElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgSetElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgSetElement {}

impl Handle for SvgSetElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgSetElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGSetElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `SVGAnimateMotionElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGAnimateMotionElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGAnimateMotionElement"))]
pub struct SvgAnimateMotionElement {
    pub(in crate::sys) parent: SvgAnimationElement,
}

impl std::ops::Deref for SvgAnimateMotionElement {
    type Target = SvgAnimationElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgAnimationElement {
        &self.parent
    }
}

impl Clone for SvgAnimateMotionElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgAnimateMotionElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgAnimateMotionElement {}

impl Handle for SvgAnimateMotionElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgAnimateMotionElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGAnimateMotionElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `SVGMPathElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGMPathElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGMPathElement"))]
pub struct SvgmPathElement {
    pub(in crate::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgmPathElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgmPathElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgmPathElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgmPathElement {}

impl Handle for SvgmPathElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgmPathElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGMPathElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
