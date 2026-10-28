// What `svg-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGMPathElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGMPathElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGMPathElement"))]
pub struct SvgmPathElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgmPathElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgmPathElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgmPathElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgmPathElement {}

impl Handle for SvgmPathElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgmPathElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGMPathElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `SVGAnimateTransformElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGAnimateTransformElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGAnimateTransformElement"))]
pub struct SvgAnimateTransformElement {
    pub(in crate::web::sys) parent: SvgAnimationElement,
}

impl std::ops::Deref for SvgAnimateTransformElement {
    type Target = SvgAnimationElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgAnimationElement {
        &self.parent
    }
}

impl Clone for SvgAnimateTransformElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgAnimateTransformElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgAnimateTransformElement {}

impl Handle for SvgAnimateTransformElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgAnimateTransformElement {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "SVGAnimateTransformElement")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
