// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgViewElement {
    /// `SVGViewElement.viewBox`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "viewBox"))]
    pub fn view_box(&self) -> SvgAnimatedRect {
        match self.absent {}
    }

    /// `SVGViewElement.preserveAspectRatio`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "preserveAspectRatio"))]
    pub fn preserve_aspect_ratio(&self) -> SvgAnimatedPreserveAspectRatio {
        match self.absent {}
    }
}

impl Document {
    /// `Document.rootElement`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.rootElement`).
    #[cfg_attr(rydshift, rydshift::host(getter = "rootElement"))]
    pub fn root_element(
        &self,
        feature: crate::features::DocumentRootElement,
    ) -> Option<SvgsvgElement> {
        let _ = feature;
        match self.absent {}
    }
}

impl SvgfeImageElement {
    /// `SVGFEImageElement.href`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "href"))]
    pub fn href(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

impl SvgAnimationElement {
    /// `SVGAnimationElement.requiredExtensions`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "requiredExtensions"))]
    pub fn required_extensions(&self) -> SvgStringList {
        match self.absent {}
    }

    /// `SVGAnimationElement.systemLanguage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "systemLanguage"))]
    pub fn system_language(&self) -> SvgStringList {
        match self.absent {}
    }
}

impl SvgmPathElement {
    /// `SVGMPathElement.href`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "href"))]
    pub fn href(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}
