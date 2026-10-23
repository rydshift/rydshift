// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Element {
    /// `Element.setHTML`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Element.setHTML`).
    #[cfg_attr(rydshift, rydshift::host(method = "setHTML", throws))]
    pub fn set_html(
        &self,
        feature: crate::features::ElementSetHtml,
        html: &str,
    ) -> Result<(), JsError> {
        let _ = (feature, html);
        match self.absent {}
    }

    /// `Element.setHTML`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Element.setHTML`).
    #[cfg_attr(rydshift, rydshift::host(method = "setHTML", throws))]
    pub fn set_html_with_options(
        &self,
        feature: crate::features::ElementSetHtml,
        html: &str,
        options: &SetHtmlOptions,
    ) -> Result<(), JsError> {
        let _ = (feature, html, options);
        match self.absent {}
    }

    /// `Element.setHTMLUnsafe`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.setHTMLUnsafe`).
    #[cfg_attr(rydshift, rydshift::host(method = "setHTMLUnsafe", throws))]
    pub fn set_html_unsafe(
        &self,
        feature: crate::features::ElementSetHtmlUnsafe,
        html: TrustedHtmlOrString,
    ) -> Result<(), JsError> {
        let _ = (feature, html);
        match self.absent {}
    }

    /// `Element.setHTMLUnsafe`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.setHTMLUnsafe`).
    #[cfg_attr(rydshift, rydshift::host(method = "setHTMLUnsafe", throws))]
    pub fn set_html_unsafe_with_options(
        &self,
        feature: crate::features::ElementSetHtmlUnsafe,
        html: TrustedHtmlOrString,
        options: &SetHtmlUnsafeOptions,
    ) -> Result<(), JsError> {
        let _ = (feature, html, options);
        match self.absent {}
    }

    /// `Element.getHTML`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.getHTML`).
    #[cfg_attr(rydshift, rydshift::host(method = "getHTML"))]
    pub fn get_html(&self, feature: crate::features::ElementGetHtml) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.getHTML`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.getHTML`).
    #[cfg_attr(rydshift, rydshift::host(method = "getHTML"))]
    pub fn get_html_with_options(
        &self,
        feature: crate::features::ElementGetHtml,
        options: &GetHtmlOptions,
    ) -> String {
        let _ = (feature, options);
        match self.absent {}
    }

    /// `Element.innerHTML`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "innerHTML"))]
    pub fn inner_html(&self) -> TrustedHtmlOrString {
        match self.absent {}
    }

    /// `Element.innerHTML`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "innerHTML", throws))]
    pub fn set_inner_html(&self, value: TrustedHtmlOrString) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `Element.outerHTML`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "outerHTML", throws))]
    pub fn outer_html(&self) -> Result<TrustedHtmlOrString, JsError> {
        match self.absent {}
    }

    /// `Element.outerHTML`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "outerHTML", throws))]
    pub fn set_outer_html(&self, value: TrustedHtmlOrString) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }
}

impl Element {
    /// `Element.insertAdjacentHTML`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "insertAdjacentHTML", throws))]
    pub fn insert_adjacent_html(
        &self,
        position: &str,
        string: TrustedHtmlOrString,
    ) -> Result<(), JsError> {
        let _ = (position, string);
        match self.absent {}
    }
}

impl Range {
    /// `Range.createContextualFragment`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "createContextualFragment", throws))]
    pub fn create_contextual_fragment(
        &self,
        string: TrustedHtmlOrString,
    ) -> Result<DocumentFragment, JsError> {
        let _ = string;
        match self.absent {}
    }
}

/// `HTMLAllCollection`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLAllCollection).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLAllCollection`).
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLAllCollection"))]
pub struct HtmlAllCollection {
    pub(in crate::sys) absent: Absent,
}

impl Clone for HtmlAllCollection {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlAllCollection {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlAllCollection {}

impl Handle for HtmlAllCollection {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlAllCollection {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLAllCollection"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
