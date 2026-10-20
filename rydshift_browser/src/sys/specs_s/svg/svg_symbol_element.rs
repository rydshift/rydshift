// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGSymbolElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGSymbolElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGSymbolElement"))]
pub struct SvgSymbolElement {
    pub(in crate::sys) parent: SvgGraphicsElement,
}

impl std::ops::Deref for SvgSymbolElement {
    type Target = SvgGraphicsElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgGraphicsElement {
        &self.parent
    }
}

impl Clone for SvgSymbolElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgSymbolElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgSymbolElement {}

impl Handle for SvgSymbolElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgSymbolElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGSymbolElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgSymbolElement {
    /// `SVGSymbolElement.viewBox`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "viewBox"))]
    pub fn view_box(&self) -> SvgAnimatedRect {
        match self.absent {}
    }

    /// `SVGSymbolElement.preserveAspectRatio`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "preserveAspectRatio"))]
    pub fn preserve_aspect_ratio(&self) -> SvgAnimatedPreserveAspectRatio {
        match self.absent {}
    }
}

/// `SVGUseElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGUseElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGUseElement"))]
pub struct SvgUseElement {
    pub(in crate::sys) parent: SvgGraphicsElement,
}

impl std::ops::Deref for SvgUseElement {
    type Target = SvgGraphicsElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgGraphicsElement {
        &self.parent
    }
}

impl Clone for SvgUseElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgUseElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgUseElement {}

impl Handle for SvgUseElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgUseElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGUseElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgUseElement {
    /// `SVGUseElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGUseElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGUseElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGUseElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGUseElement.href`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "href"))]
    pub fn href(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

/// `SVGSwitchElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGSwitchElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGSwitchElement"))]
pub struct SvgSwitchElement {
    pub(in crate::sys) parent: SvgGraphicsElement,
}

impl std::ops::Deref for SvgSwitchElement {
    type Target = SvgGraphicsElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgGraphicsElement {
        &self.parent
    }
}

impl Clone for SvgSwitchElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgSwitchElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgSwitchElement {}

impl Handle for SvgSwitchElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgSwitchElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGSwitchElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
