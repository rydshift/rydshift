// What `wai-aria` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ElementInternals {
    /// `ElementInternals.role`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "role"))]
    pub fn role(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.role`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "role"))]
    pub fn set_role(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaActiveDescendantElement`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaActiveDescendantElement`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaActiveDescendantElement"))]
    pub fn aria_active_descendant_element(
        &self,
        feature: crate::features::ElementInternalsAriaActiveDescendantElement,
    ) -> Option<Element> {
        let _ = feature;
        match self.absent {}
    }

    /// `ElementInternals.ariaActiveDescendantElement`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaActiveDescendantElement`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaActiveDescendantElement"))]
    pub fn set_aria_active_descendant_element(
        &self,
        feature: crate::features::ElementInternalsAriaActiveDescendantElement,
        value: Option<&Element>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `ElementInternals.ariaAtomic`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaAtomic"))]
    pub fn aria_atomic(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaAtomic`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaAtomic"))]
    pub fn set_aria_atomic(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaAutoComplete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaAutoComplete"))]
    pub fn aria_auto_complete(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaAutoComplete`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaAutoComplete"))]
    pub fn set_aria_auto_complete(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaBrailleLabel`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaBrailleLabel`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaBrailleLabel"))]
    pub fn aria_braille_label(
        &self,
        feature: crate::features::ElementInternalsAriaBrailleLabel,
    ) -> Option<String> {
        let _ = feature;
        match self.absent {}
    }

    /// `ElementInternals.ariaBrailleLabel`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaBrailleLabel`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaBrailleLabel"))]
    pub fn set_aria_braille_label(
        &self,
        feature: crate::features::ElementInternalsAriaBrailleLabel,
        value: Option<&str>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl ElementInternals {
    /// `ElementInternals.ariaBrailleRoleDescription`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaBrailleRoleDescription`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaBrailleRoleDescription"))]
    pub fn aria_braille_role_description(
        &self,
        feature: crate::features::ElementInternalsAriaBrailleRoleDescription,
    ) -> Option<String> {
        let _ = feature;
        match self.absent {}
    }

    /// `ElementInternals.ariaBrailleRoleDescription`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaBrailleRoleDescription`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaBrailleRoleDescription"))]
    pub fn set_aria_braille_role_description(
        &self,
        feature: crate::features::ElementInternalsAriaBrailleRoleDescription,
        value: Option<&str>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `ElementInternals.ariaBusy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaBusy"))]
    pub fn aria_busy(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaBusy`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaBusy"))]
    pub fn set_aria_busy(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaChecked`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaChecked"))]
    pub fn aria_checked(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaChecked`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaChecked"))]
    pub fn set_aria_checked(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaColCount`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaColCount"))]
    pub fn aria_col_count(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaColCount`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaColCount"))]
    pub fn set_aria_col_count(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaColIndex`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaColIndex"))]
    pub fn aria_col_index(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaColIndex`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaColIndex"))]
    pub fn set_aria_col_index(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}
