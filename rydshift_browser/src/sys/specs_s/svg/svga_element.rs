// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGAElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGAElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGAElement"))]
pub struct SvgaElement {
    pub(in crate::sys) parent: SvgGraphicsElement,
}

impl std::ops::Deref for SvgaElement {
    type Target = SvgGraphicsElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgGraphicsElement {
        &self.parent
    }
}

impl Clone for SvgaElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgaElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgaElement {}

impl Handle for SvgaElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgaElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGAElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgaElement {
    /// `SVGAElement.target`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "target"))]
    pub fn target(&self) -> SvgAnimatedString {
        match self.absent {}
    }

    /// `SVGAElement.download`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SVGAElement.download`).
    #[cfg_attr(rydshift, rydshift::host(getter = "download"))]
    pub fn download(&self, feature: crate::features::SvgaElementDownload) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGAElement.download`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SVGAElement.download`).
    #[cfg_attr(rydshift, rydshift::host(setter = "download"))]
    pub fn set_download(&self, feature: crate::features::SvgaElementDownload, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SVGAElement.ping`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SVGAElement.ping`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ping"))]
    pub fn ping(&self, feature: crate::features::SvgaElementPing) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGAElement.ping`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SVGAElement.ping`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ping"))]
    pub fn set_ping(&self, feature: crate::features::SvgaElementPing, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SVGAElement.rel`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGAElement.rel`).
    #[cfg_attr(rydshift, rydshift::host(getter = "rel"))]
    pub fn rel(&self, feature: crate::features::SvgaElementRel) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGAElement.rel`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGAElement.rel`).
    #[cfg_attr(rydshift, rydshift::host(setter = "rel"))]
    pub fn set_rel(&self, feature: crate::features::SvgaElementRel, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SVGAElement.relList`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGAElement.relList`).
    #[cfg_attr(rydshift, rydshift::host(getter = "relList"))]
    pub fn rel_list(&self, feature: crate::features::SvgaElementRelList) -> DomTokenList {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGAElement.referrerPolicy`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SVGAElement.referrerPolicy`).
    #[cfg_attr(rydshift, rydshift::host(getter = "referrerPolicy"))]
    pub fn referrer_policy(&self, feature: crate::features::SvgaElementReferrerPolicy) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGAElement.referrerPolicy`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SVGAElement.referrerPolicy`).
    #[cfg_attr(rydshift, rydshift::host(setter = "referrerPolicy"))]
    pub fn set_referrer_policy(
        &self,
        feature: crate::features::SvgaElementReferrerPolicy,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl SvgaElement {
    /// `SVGAElement.href`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "href"))]
    pub fn href(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

/// `SVGViewElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGViewElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGViewElement"))]
pub struct SvgViewElement {
    pub(in crate::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgViewElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgViewElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgViewElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgViewElement {}

impl Handle for SvgViewElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgViewElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGViewElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
