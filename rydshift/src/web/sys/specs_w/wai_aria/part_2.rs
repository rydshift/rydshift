// What `wai-aria` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Element {
    /// `Element.ariaDescription`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaDescription"))]
    pub fn aria_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaDescription`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaDescription"))]
    pub fn set_aria_description(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaDetailsElements`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaDetailsElements`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaDetailsElements"))]
    pub fn aria_details_elements(
        &self,
        feature: crate::web::sys::features::ElementAriaDetailsElements,
    ) -> Option<Vec<Element>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.ariaDetailsElements`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaDetailsElements`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaDetailsElements"))]
    pub fn set_aria_details_elements(
        &self,
        feature: crate::web::sys::features::ElementAriaDetailsElements,
        value: Option<&[Element]>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Element.ariaDisabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaDisabled"))]
    pub fn aria_disabled(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaDisabled`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaDisabled"))]
    pub fn set_aria_disabled(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaErrorMessageElements`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaErrorMessageElements`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaErrorMessageElements"))]
    pub fn aria_error_message_elements(
        &self,
        feature: crate::web::sys::features::ElementAriaErrorMessageElements,
    ) -> Option<Vec<Element>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.ariaErrorMessageElements`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaErrorMessageElements`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaErrorMessageElements"))]
    pub fn set_aria_error_message_elements(
        &self,
        feature: crate::web::sys::features::ElementAriaErrorMessageElements,
        value: Option<&[Element]>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Element.ariaExpanded`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaExpanded"))]
    pub fn aria_expanded(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaExpanded`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaExpanded"))]
    pub fn set_aria_expanded(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

impl Element {
    /// `Element.ariaFlowToElements`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaFlowToElements`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaFlowToElements"))]
    pub fn aria_flow_to_elements(
        &self,
        feature: crate::web::sys::features::ElementAriaFlowToElements,
    ) -> Option<Vec<Element>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.ariaFlowToElements`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaFlowToElements`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaFlowToElements"))]
    pub fn set_aria_flow_to_elements(
        &self,
        feature: crate::web::sys::features::ElementAriaFlowToElements,
        value: Option<&[Element]>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Element.ariaHasPopup`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaHasPopup"))]
    pub fn aria_has_popup(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaHasPopup`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaHasPopup"))]
    pub fn set_aria_has_popup(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaHidden`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaHidden"))]
    pub fn aria_hidden(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaHidden`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaHidden"))]
    pub fn set_aria_hidden(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaInvalid`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaInvalid"))]
    pub fn aria_invalid(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaInvalid`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaInvalid"))]
    pub fn set_aria_invalid(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaKeyShortcuts`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ariaKeyShortcuts"))]
    pub fn aria_key_shortcuts(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaKeyShortcuts`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ariaKeyShortcuts"))]
    pub fn set_aria_key_shortcuts(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}
