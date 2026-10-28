// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLIFrameElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLIFrameElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLIFrameElement"))]
pub struct HtmliFrameElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmliFrameElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmliFrameElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmliFrameElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmliFrameElement {}

impl Handle for HtmliFrameElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmliFrameElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLIFrameElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmliFrameElement {
    /// `HTMLIFrameElement.src`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "src"))]
    pub fn src(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.src`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "src"))]
    pub fn set_src(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.srcdoc`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "srcdoc"))]
    pub fn srcdoc(&self) -> TrustedHtmlOrString {
        match self.absent {}
    }

    /// `HTMLIFrameElement.srcdoc`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "srcdoc", throws))]
    pub fn set_srcdoc(&self, value: TrustedHtmlOrString) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.name`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "name"))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.sandbox`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sandbox"))]
    pub fn sandbox(&self) -> DomTokenList {
        match self.absent {}
    }

    /// `HTMLIFrameElement.allow`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "allow"))]
    pub fn allow(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.allow`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "allow"))]
    pub fn set_allow(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.allowFullscreen`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.allowFullscreen`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "allowFullscreen"))]
    pub fn allow_fullscreen(
        &self,
        feature: crate::web::sys::features::HtmliFrameElementAllowFullscreen,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }
}

impl HtmliFrameElement {
    /// `HTMLIFrameElement.allowFullscreen`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.allowFullscreen`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "allowFullscreen"))]
    pub fn set_allow_fullscreen(
        &self,
        feature: crate::web::sys::features::HtmliFrameElementAllowFullscreen,
        value: bool,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLIFrameElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.width`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "width"))]
    pub fn set_width(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.height`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "height"))]
    pub fn set_height(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.referrerPolicy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "referrerPolicy"))]
    pub fn referrer_policy(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.referrerPolicy`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "referrerPolicy"))]
    pub fn set_referrer_policy(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.loading`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "loading"))]
    pub fn loading(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.loading`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "loading"))]
    pub fn set_loading(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.contentDocument`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "contentDocument"))]
    pub fn content_document(&self) -> Option<Document> {
        match self.absent {}
    }
}
