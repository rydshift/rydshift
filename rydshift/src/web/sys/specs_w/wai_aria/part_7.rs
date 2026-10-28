// What `wai-aria` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ElementInternals {
    /// `ElementInternals.ariaColIndexText`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ElementInternals.ariaColIndexText`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaColIndexText"))]
    pub fn aria_col_index_text(
        &self,
        feature: crate::web::sys::features::ElementInternalsAriaColIndexText,
    ) -> Option<String> {
        let _ = feature;
        match self.absent {}
    }

    /// `ElementInternals.ariaColIndexText`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ElementInternals.ariaColIndexText`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaColIndexText"))]
    pub fn set_aria_col_index_text(
        &self,
        feature: crate::web::sys::features::ElementInternalsAriaColIndexText,
        value: Option<&str>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `ElementInternals.ariaColSpan`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaColSpan"))]
    pub fn aria_col_span(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaColSpan`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaColSpan"))]
    pub fn set_aria_col_span(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaControlsElements`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaControlsElements`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaControlsElements"))]
    pub fn aria_controls_elements(
        &self,
        feature: crate::web::sys::features::ElementInternalsAriaControlsElements,
    ) -> Option<Vec<Element>> {
        let _ = feature;
        match self.absent {}
    }

    /// `ElementInternals.ariaControlsElements`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaControlsElements`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaControlsElements"))]
    pub fn set_aria_controls_elements(
        &self,
        feature: crate::web::sys::features::ElementInternalsAriaControlsElements,
        value: Option<&[Element]>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `ElementInternals.ariaCurrent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaCurrent"))]
    pub fn aria_current(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaCurrent`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaCurrent"))]
    pub fn set_aria_current(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaDescribedByElements`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaDescribedByElements`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaDescribedByElements"))]
    pub fn aria_described_by_elements(
        &self,
        feature: crate::web::sys::features::ElementInternalsAriaDescribedByElements,
    ) -> Option<Vec<Element>> {
        let _ = feature;
        match self.absent {}
    }

    /// `ElementInternals.ariaDescribedByElements`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaDescribedByElements`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaDescribedByElements"))]
    pub fn set_aria_described_by_elements(
        &self,
        feature: crate::web::sys::features::ElementInternalsAriaDescribedByElements,
        value: Option<&[Element]>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
