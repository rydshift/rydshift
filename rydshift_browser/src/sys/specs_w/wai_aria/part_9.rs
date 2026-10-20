// What `wai-aria` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ElementInternals {
    /// `ElementInternals.ariaLabel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaLabel"))]
    pub fn aria_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaLabel`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaLabel"))]
    pub fn set_aria_label(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaLabelledByElements`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaLabelledByElements`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaLabelledByElements"))]
    pub fn aria_labelled_by_elements(
        &self,
        feature: crate::features::ElementInternalsAriaLabelledByElements,
    ) -> Option<Vec<Element>> {
        let _ = feature;
        match self.absent {}
    }

    /// `ElementInternals.ariaLabelledByElements`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaLabelledByElements`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaLabelledByElements"))]
    pub fn set_aria_labelled_by_elements(
        &self,
        feature: crate::features::ElementInternalsAriaLabelledByElements,
        value: Option<&[Element]>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `ElementInternals.ariaLevel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaLevel"))]
    pub fn aria_level(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaLevel`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaLevel"))]
    pub fn set_aria_level(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaLive`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaLive"))]
    pub fn aria_live(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaLive`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaLive"))]
    pub fn set_aria_live(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaModal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaModal"))]
    pub fn aria_modal(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaModal`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaModal"))]
    pub fn set_aria_modal(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

impl ElementInternals {
    /// `ElementInternals.ariaMultiLine`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaMultiLine"))]
    pub fn aria_multi_line(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaMultiLine`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaMultiLine"))]
    pub fn set_aria_multi_line(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaMultiSelectable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaMultiSelectable"))]
    pub fn aria_multi_selectable(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaMultiSelectable`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaMultiSelectable"))]
    pub fn set_aria_multi_selectable(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaOrientation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaOrientation"))]
    pub fn aria_orientation(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaOrientation`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaOrientation"))]
    pub fn set_aria_orientation(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.ariaOwnsElements`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaOwnsElements`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaOwnsElements"))]
    pub fn aria_owns_elements(
        &self,
        feature: crate::features::ElementInternalsAriaOwnsElements,
    ) -> Option<Vec<Element>> {
        let _ = feature;
        match self.absent {}
    }

    /// `ElementInternals.ariaOwnsElements`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaOwnsElements`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaOwnsElements"))]
    pub fn set_aria_owns_elements(
        &self,
        feature: crate::features::ElementInternalsAriaOwnsElements,
        value: Option<&[Element]>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `ElementInternals.ariaPlaceholder`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaPlaceholder"))]
    pub fn aria_placeholder(&self) -> Option<String> {
        match self.absent {}
    }

    /// `ElementInternals.ariaPlaceholder`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaPlaceholder"))]
    pub fn set_aria_placeholder(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}
