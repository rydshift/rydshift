// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGPatternElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGPatternElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::web(interface = "SVGPatternElement"))]
pub struct SvgPatternElement {
    pub(in crate::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgPatternElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgPatternElement {
    #[cfg_attr(rydshift, rydshift::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgPatternElement {
    #[cfg_attr(rydshift, rydshift::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgPatternElement {}

impl Handle for SvgPatternElement {
    #[cfg_attr(rydshift, rydshift::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgPatternElement {
    #[cfg_attr(rydshift, rydshift::web(instance_of = "SVGPatternElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgPatternElement {
    /// `SVGPatternElement.patternUnits`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "patternUnits"))]
    pub fn pattern_units(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGPatternElement.patternContentUnits`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "patternContentUnits"))]
    pub fn pattern_content_units(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGPatternElement.patternTransform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "patternTransform"))]
    pub fn pattern_transform(&self) -> SvgAnimatedTransformList {
        match self.absent {}
    }

    /// `SVGPatternElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGPatternElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGPatternElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGPatternElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGPatternElement.viewBox`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "viewBox"))]
    pub fn view_box(&self) -> SvgAnimatedRect {
        match self.absent {}
    }

    /// `SVGPatternElement.preserveAspectRatio`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "preserveAspectRatio"))]
    pub fn preserve_aspect_ratio(&self) -> SvgAnimatedPreserveAspectRatio {
        match self.absent {}
    }

    /// `SVGPatternElement.href`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "href"))]
    pub fn href(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

/// `SVGScriptElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGScriptElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::web(interface = "SVGScriptElement"))]
pub struct SvgScriptElement {
    pub(in crate::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgScriptElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgScriptElement {
    #[cfg_attr(rydshift, rydshift::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgScriptElement {
    #[cfg_attr(rydshift, rydshift::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgScriptElement {}

impl Handle for SvgScriptElement {
    #[cfg_attr(rydshift, rydshift::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgScriptElement {
    #[cfg_attr(rydshift, rydshift::web(instance_of = "SVGScriptElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgScriptElement {
    /// `SVGScriptElement.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `SVGScriptElement.type`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "type"))]
    pub fn set_type_(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGScriptElement.crossOrigin`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGScriptElement.crossOrigin`).
    #[cfg_attr(rydshift, rydshift::web(getter = "crossOrigin"))]
    pub fn cross_origin(
        &self,
        feature: crate::features::SvgScriptElementCrossOrigin,
    ) -> Option<String> {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGScriptElement.crossOrigin`, written.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGScriptElement.crossOrigin`).
    #[cfg_attr(rydshift, rydshift::web(setter = "crossOrigin"))]
    pub fn set_cross_origin(
        &self,
        feature: crate::features::SvgScriptElementCrossOrigin,
        value: Option<&str>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SVGScriptElement.href`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "href"))]
    pub fn href(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}
