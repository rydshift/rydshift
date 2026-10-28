// What `wai-aria` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Element {
    /// `Element.ariaLabel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaLabel"))]
    pub fn aria_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaLabel`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaLabel"))]
    pub fn set_aria_label(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaLabelledByElements`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaLabelledByElements`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaLabelledByElements"))]
    pub fn aria_labelled_by_elements(
        &self,
        feature: crate::web::sys::features::ElementAriaLabelledByElements,
    ) -> Option<Vec<Element>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.ariaLabelledByElements`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaLabelledByElements`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaLabelledByElements"))]
    pub fn set_aria_labelled_by_elements(
        &self,
        feature: crate::web::sys::features::ElementAriaLabelledByElements,
        value: Option<&[Element]>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Element.ariaLevel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaLevel"))]
    pub fn aria_level(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaLevel`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaLevel"))]
    pub fn set_aria_level(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaLive`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaLive"))]
    pub fn aria_live(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaLive`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaLive"))]
    pub fn set_aria_live(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaModal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaModal"))]
    pub fn aria_modal(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaModal`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaModal"))]
    pub fn set_aria_modal(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

impl Element {
    /// `Element.ariaMultiLine`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaMultiLine"))]
    pub fn aria_multi_line(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaMultiLine`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaMultiLine"))]
    pub fn set_aria_multi_line(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaMultiSelectable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaMultiSelectable"))]
    pub fn aria_multi_selectable(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaMultiSelectable`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaMultiSelectable"))]
    pub fn set_aria_multi_selectable(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaOrientation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaOrientation"))]
    pub fn aria_orientation(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaOrientation`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaOrientation"))]
    pub fn set_aria_orientation(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaOwnsElements`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaOwnsElements`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaOwnsElements"))]
    pub fn aria_owns_elements(
        &self,
        feature: crate::web::sys::features::ElementAriaOwnsElements,
    ) -> Option<Vec<Element>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.ariaOwnsElements`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaOwnsElements`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaOwnsElements"))]
    pub fn set_aria_owns_elements(
        &self,
        feature: crate::web::sys::features::ElementAriaOwnsElements,
        value: Option<&[Element]>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Element.ariaPlaceholder`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaPlaceholder"))]
    pub fn aria_placeholder(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaPlaceholder`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaPlaceholder"))]
    pub fn set_aria_placeholder(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}
