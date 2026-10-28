// What `wai-aria` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Element {
    /// `Element.ariaBrailleRoleDescription`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaBrailleRoleDescription`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaBrailleRoleDescription"))]
    pub fn aria_braille_role_description(
        &self,
        feature: crate::web::sys::features::ElementAriaBrailleRoleDescription,
    ) -> Option<String> {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.ariaBrailleRoleDescription`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaBrailleRoleDescription`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaBrailleRoleDescription"))]
    pub fn set_aria_braille_role_description(
        &self,
        feature: crate::web::sys::features::ElementAriaBrailleRoleDescription,
        value: Option<&str>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Element.ariaBusy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaBusy"))]
    pub fn aria_busy(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaBusy`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaBusy"))]
    pub fn set_aria_busy(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaChecked`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaChecked"))]
    pub fn aria_checked(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaChecked`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaChecked"))]
    pub fn set_aria_checked(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaColCount`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaColCount"))]
    pub fn aria_col_count(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaColCount`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaColCount"))]
    pub fn set_aria_col_count(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaColIndex`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaColIndex"))]
    pub fn aria_col_index(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaColIndex`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaColIndex"))]
    pub fn set_aria_col_index(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

impl Element {
    /// `Element.ariaColIndexText`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaColIndexText`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaColIndexText"))]
    pub fn aria_col_index_text(
        &self,
        feature: crate::web::sys::features::ElementAriaColIndexText,
    ) -> Option<String> {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.ariaColIndexText`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaColIndexText`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaColIndexText"))]
    pub fn set_aria_col_index_text(
        &self,
        feature: crate::web::sys::features::ElementAriaColIndexText,
        value: Option<&str>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Element.ariaColSpan`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaColSpan"))]
    pub fn aria_col_span(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaColSpan`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaColSpan"))]
    pub fn set_aria_col_span(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaControlsElements`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaControlsElements`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaControlsElements"))]
    pub fn aria_controls_elements(
        &self,
        feature: crate::web::sys::features::ElementAriaControlsElements,
    ) -> Option<Vec<Element>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.ariaControlsElements`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaControlsElements`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaControlsElements"))]
    pub fn set_aria_controls_elements(
        &self,
        feature: crate::web::sys::features::ElementAriaControlsElements,
        value: Option<&[Element]>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Element.ariaCurrent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaCurrent"))]
    pub fn aria_current(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaCurrent`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaCurrent"))]
    pub fn set_aria_current(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaDescribedByElements`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaDescribedByElements`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaDescribedByElements"))]
    pub fn aria_described_by_elements(
        &self,
        feature: crate::web::sys::features::ElementAriaDescribedByElements,
    ) -> Option<Vec<Element>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.ariaDescribedByElements`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaDescribedByElements`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaDescribedByElements"))]
    pub fn set_aria_described_by_elements(
        &self,
        feature: crate::web::sys::features::ElementAriaDescribedByElements,
        value: Option<&[Element]>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
