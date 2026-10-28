// What `filter-effects` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGFEFuncRElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFEFuncRElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGFEFuncRElement"))]
pub struct SvgfeFuncRElement {
    pub(in crate::web::sys) parent: SvgComponentTransferFunctionElement,
}

impl std::ops::Deref for SvgfeFuncRElement {
    type Target = SvgComponentTransferFunctionElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgComponentTransferFunctionElement {
        &self.parent
    }
}

impl Clone for SvgfeFuncRElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeFuncRElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeFuncRElement {}

impl Handle for SvgfeFuncRElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeFuncRElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGFEFuncRElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `SVGFEFuncGElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFEFuncGElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGFEFuncGElement"))]
pub struct SvgfeFuncGElement {
    pub(in crate::web::sys) parent: SvgComponentTransferFunctionElement,
}

impl std::ops::Deref for SvgfeFuncGElement {
    type Target = SvgComponentTransferFunctionElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgComponentTransferFunctionElement {
        &self.parent
    }
}

impl Clone for SvgfeFuncGElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeFuncGElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeFuncGElement {}

impl Handle for SvgfeFuncGElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeFuncGElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGFEFuncGElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `SVGFEFuncBElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFEFuncBElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGFEFuncBElement"))]
pub struct SvgfeFuncBElement {
    pub(in crate::web::sys) parent: SvgComponentTransferFunctionElement,
}

impl std::ops::Deref for SvgfeFuncBElement {
    type Target = SvgComponentTransferFunctionElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgComponentTransferFunctionElement {
        &self.parent
    }
}

impl Clone for SvgfeFuncBElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeFuncBElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeFuncBElement {}

impl Handle for SvgfeFuncBElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeFuncBElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGFEFuncBElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `SVGFEFuncAElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFEFuncAElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGFEFuncAElement"))]
pub struct SvgfeFuncAElement {
    pub(in crate::web::sys) parent: SvgComponentTransferFunctionElement,
}

impl std::ops::Deref for SvgfeFuncAElement {
    type Target = SvgComponentTransferFunctionElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgComponentTransferFunctionElement {
        &self.parent
    }
}

impl Clone for SvgfeFuncAElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeFuncAElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeFuncAElement {}

impl Handle for SvgfeFuncAElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeFuncAElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGFEFuncAElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
