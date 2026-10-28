// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGTextPathElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGTextPathElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGTextPathElement"))]
pub struct SvgTextPathElement {
    pub(in crate::web::sys) parent: SvgTextContentElement,
}

impl std::ops::Deref for SvgTextPathElement {
    type Target = SvgTextContentElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgTextContentElement {
        &self.parent
    }
}

impl Clone for SvgTextPathElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgTextPathElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgTextPathElement {}

impl Handle for SvgTextPathElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgTextPathElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGTextPathElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgTextPathElement {
    /// `SVGTextPathElement.startOffset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "startOffset"))]
    pub fn start_offset(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGTextPathElement.method`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "method"))]
    pub fn method(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGTextPathElement.spacing`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "spacing"))]
    pub fn spacing(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGTextPathElement.href`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "href"))]
    pub fn href(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

impl SvgTextPathElement {
    /// `SVGTextPathElement.TEXTPATH_METHODTYPE_UNKNOWN`.
    pub const TEXTPATH_METHODTYPE_UNKNOWN: u16 = 0;

    /// `SVGTextPathElement.TEXTPATH_METHODTYPE_ALIGN`.
    pub const TEXTPATH_METHODTYPE_ALIGN: u16 = 1;

    /// `SVGTextPathElement.TEXTPATH_METHODTYPE_STRETCH`.
    pub const TEXTPATH_METHODTYPE_STRETCH: u16 = 2;

    /// `SVGTextPathElement.TEXTPATH_SPACINGTYPE_UNKNOWN`.
    pub const TEXTPATH_SPACINGTYPE_UNKNOWN: u16 = 0;

    /// `SVGTextPathElement.TEXTPATH_SPACINGTYPE_AUTO`.
    pub const TEXTPATH_SPACINGTYPE_AUTO: u16 = 1;

    /// `SVGTextPathElement.TEXTPATH_SPACINGTYPE_EXACT`.
    pub const TEXTPATH_SPACINGTYPE_EXACT: u16 = 2;
}

/// `SVGImageElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGImageElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGImageElement"))]
pub struct SvgImageElement {
    pub(in crate::web::sys) parent: SvgGraphicsElement,
}

impl std::ops::Deref for SvgImageElement {
    type Target = SvgGraphicsElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgGraphicsElement {
        &self.parent
    }
}

impl Clone for SvgImageElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgImageElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgImageElement {}

impl Handle for SvgImageElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgImageElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGImageElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgImageElement {
    /// `SVGImageElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGImageElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGImageElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGImageElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGImageElement.preserveAspectRatio`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "preserveAspectRatio"))]
    pub fn preserve_aspect_ratio(&self) -> SvgAnimatedPreserveAspectRatio {
        match self.absent {}
    }

    /// `SVGImageElement.crossOrigin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "crossOrigin"))]
    pub fn cross_origin(&self) -> Option<String> {
        match self.absent {}
    }

    /// `SVGImageElement.crossOrigin`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "crossOrigin"))]
    pub fn set_cross_origin(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGImageElement.href`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "href"))]
    pub fn href(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}
