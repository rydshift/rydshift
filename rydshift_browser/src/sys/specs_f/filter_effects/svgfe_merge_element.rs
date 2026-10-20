// What `filter-effects` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGFEMergeElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFEMergeElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGFEMergeElement"))]
pub struct SvgfeMergeElement {
    pub(in crate::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeMergeElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeMergeElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeMergeElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeMergeElement {}

impl Handle for SvgfeMergeElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeMergeElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGFEMergeElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgfeMergeElement {
    /// `SVGFEMergeElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEMergeElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEMergeElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEMergeElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEMergeElement.result`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "result"))]
    pub fn result(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

/// `SVGFEMergeNodeElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFEMergeNodeElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGFEMergeNodeElement"))]
pub struct SvgfeMergeNodeElement {
    pub(in crate::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeMergeNodeElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeMergeNodeElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeMergeNodeElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeMergeNodeElement {}

impl Handle for SvgfeMergeNodeElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeMergeNodeElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGFEMergeNodeElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgfeMergeNodeElement {
    /// `SVGFEMergeNodeElement.in1`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "in1"))]
    pub fn in_1(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

/// `SVGFEMorphologyElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFEMorphologyElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGFEMorphologyElement"))]
pub struct SvgfeMorphologyElement {
    pub(in crate::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeMorphologyElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeMorphologyElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeMorphologyElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeMorphologyElement {}

impl Handle for SvgfeMorphologyElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeMorphologyElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGFEMorphologyElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
