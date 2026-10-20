// What `wai-aria` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.ariaNotify`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.ariaNotify`).
    #[cfg_attr(rydshift, rydshift::host(method = "ariaNotify"))]
    pub fn aria_notify(&self, feature: crate::features::DocumentAriaNotify, announcement: &str) {
        let _ = (feature, announcement);
        match self.absent {}
    }

    /// `Document.ariaNotify`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.ariaNotify`).
    #[cfg_attr(rydshift, rydshift::host(method = "ariaNotify"))]
    pub fn aria_notify_with_options(
        &self,
        feature: crate::features::DocumentAriaNotify,
        announcement: &str,
        options: &AriaNotificationOptions,
    ) {
        let _ = (feature, announcement, options);
        match self.absent {}
    }
}

impl Element {
    /// `Element.role`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "role"))]
    pub fn role(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.role`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "role"))]
    pub fn set_role(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaActiveDescendantElement`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaActiveDescendantElement`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaActiveDescendantElement"))]
    pub fn aria_active_descendant_element(
        &self,
        feature: crate::features::ElementAriaActiveDescendantElement,
    ) -> Option<Element> {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.ariaActiveDescendantElement`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaActiveDescendantElement`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaActiveDescendantElement"))]
    pub fn set_aria_active_descendant_element(
        &self,
        feature: crate::features::ElementAriaActiveDescendantElement,
        value: Option<&Element>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Element.ariaAtomic`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaAtomic"))]
    pub fn aria_atomic(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaAtomic`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaAtomic"))]
    pub fn set_aria_atomic(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaAutoComplete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaAutoComplete"))]
    pub fn aria_auto_complete(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaAutoComplete`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaAutoComplete"))]
    pub fn set_aria_auto_complete(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaBrailleLabel`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaBrailleLabel`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaBrailleLabel"))]
    pub fn aria_braille_label(
        &self,
        feature: crate::features::ElementAriaBrailleLabel,
    ) -> Option<String> {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.ariaBrailleLabel`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaBrailleLabel`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaBrailleLabel"))]
    pub fn set_aria_braille_label(
        &self,
        feature: crate::features::ElementAriaBrailleLabel,
        value: Option<&str>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
