// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGTextPositioningElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGTextPositioningElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGTextPositioningElement"))]
pub struct SvgTextPositioningElement {
    pub(in crate::web::sys) parent: SvgTextContentElement,
}

impl std::ops::Deref for SvgTextPositioningElement {
    type Target = SvgTextContentElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgTextContentElement {
        &self.parent
    }
}

impl Clone for SvgTextPositioningElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgTextPositioningElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgTextPositioningElement {}

impl Handle for SvgTextPositioningElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgTextPositioningElement {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "SVGTextPositioningElement")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgTextPositioningElement {
    /// `SVGTextPositioningElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLengthList {
        match self.absent {}
    }

    /// `SVGTextPositioningElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLengthList {
        match self.absent {}
    }

    /// `SVGTextPositioningElement.dx`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "dx"))]
    pub fn dx(&self) -> SvgAnimatedLengthList {
        match self.absent {}
    }

    /// `SVGTextPositioningElement.dy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "dy"))]
    pub fn dy(&self) -> SvgAnimatedLengthList {
        match self.absent {}
    }

    /// `SVGTextPositioningElement.rotate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rotate"))]
    pub fn rotate(&self) -> SvgAnimatedNumberList {
        match self.absent {}
    }
}

/// `SVGTextElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGTextElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGTextElement"))]
pub struct SvgTextElement {
    pub(in crate::web::sys) parent: SvgTextPositioningElement,
}

impl std::ops::Deref for SvgTextElement {
    type Target = SvgTextPositioningElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgTextPositioningElement {
        &self.parent
    }
}

impl Clone for SvgTextElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgTextElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgTextElement {}

impl Handle for SvgTextElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgTextElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGTextElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `SVGTSpanElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGTSpanElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGTSpanElement"))]
pub struct SvgtSpanElement {
    pub(in crate::web::sys) parent: SvgTextPositioningElement,
}

impl std::ops::Deref for SvgtSpanElement {
    type Target = SvgTextPositioningElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgTextPositioningElement {
        &self.parent
    }
}

impl Clone for SvgtSpanElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgtSpanElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgtSpanElement {}

impl Handle for SvgtSpanElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgtSpanElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGTSpanElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
