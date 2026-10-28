// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlElement {
    /// `HTMLElement.writingSuggestions`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLElement.writingSuggestions`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "writingSuggestions"))]
    pub fn writing_suggestions(
        &self,
        feature: crate::web::sys::features::HtmlElementWritingSuggestions,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLElement.writingSuggestions`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLElement.writingSuggestions`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "writingSuggestions"))]
    pub fn set_writing_suggestions(
        &self,
        feature: crate::web::sys::features::HtmlElementWritingSuggestions,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLElement.autocapitalize`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.autocapitalize`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "autocapitalize"))]
    pub fn autocapitalize(
        &self,
        feature: crate::web::sys::features::HtmlElementAutocapitalize,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLElement.autocapitalize`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.autocapitalize`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "autocapitalize"))]
    pub fn set_autocapitalize(
        &self,
        feature: crate::web::sys::features::HtmlElementAutocapitalize,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLElement.autocorrect`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.autocorrect`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "autocorrect"))]
    pub fn autocorrect(&self, feature: crate::web::sys::features::HtmlElementAutocorrect) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLElement.autocorrect`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.autocorrect`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "autocorrect"))]
    pub fn set_autocorrect(
        &self,
        feature: crate::web::sys::features::HtmlElementAutocorrect,
        value: bool,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLElement.innerText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "innerText"))]
    pub fn inner_text(&self) -> String {
        match self.absent {}
    }

    /// `HTMLElement.innerText`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "innerText"))]
    pub fn set_inner_text(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.outerText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "outerText"))]
    pub fn outer_text(&self) -> String {
        match self.absent {}
    }

    /// `HTMLElement.outerText`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "outerText", throws))]
    pub fn set_outer_text(&self, value: &str) -> Result<(), HtmlElementSetOuterTextError> {
        let _ = value;
        match self.absent {}
    }
}
