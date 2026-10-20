// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlImageElement {
    /// `HTMLImageElement.vspace`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.vspace`).
    #[cfg_attr(rydshift, rydshift::host(setter = "vspace"))]
    pub fn set_vspace(&self, feature: crate::features::HtmlImageElementVspace, value: u32) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLImageElement.longDesc`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.longDesc`).
    #[cfg_attr(rydshift, rydshift::host(getter = "longDesc"))]
    pub fn long_desc(&self, feature: crate::features::HtmlImageElementLongDesc) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLImageElement.longDesc`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.longDesc`).
    #[cfg_attr(rydshift, rydshift::host(setter = "longDesc"))]
    pub fn set_long_desc(&self, feature: crate::features::HtmlImageElementLongDesc, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLImageElement.border`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.border`).
    #[cfg_attr(rydshift, rydshift::host(getter = "border"))]
    pub fn border(&self, feature: crate::features::HtmlImageElementBorder) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLImageElement.border`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.border`).
    #[cfg_attr(rydshift, rydshift::host(setter = "border"))]
    pub fn set_border(&self, feature: crate::features::HtmlImageElementBorder, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `HTMLIFrameElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLIFrameElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLIFrameElement"))]
pub struct HtmliFrameElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmliFrameElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmliFrameElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmliFrameElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmliFrameElement {}

impl Handle for HtmliFrameElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmliFrameElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLIFrameElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmliFrameElement {
    /// `HTMLIFrameElement.src`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "src"))]
    pub fn src(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.src`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "src"))]
    pub fn set_src(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.srcdoc`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "srcdoc"))]
    pub fn srcdoc(&self) -> TrustedHtmlOrString {
        match self.absent {}
    }

    /// `HTMLIFrameElement.srcdoc`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "srcdoc", throws))]
    pub fn set_srcdoc(&self, value: TrustedHtmlOrString) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.name`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "name"))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.sandbox`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "sandbox"))]
    pub fn sandbox(&self) -> DomTokenList {
        match self.absent {}
    }

    /// `HTMLIFrameElement.allow`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "allow"))]
    pub fn allow(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.allow`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "allow"))]
    pub fn set_allow(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.allowFullscreen`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.allowFullscreen`).
    #[cfg_attr(rydshift, rydshift::host(getter = "allowFullscreen"))]
    pub fn allow_fullscreen(
        &self,
        feature: crate::features::HtmliFrameElementAllowFullscreen,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }
}
