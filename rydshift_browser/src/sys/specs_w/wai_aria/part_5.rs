// What `wai-aria` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Element {
    /// `Element.ariaSelected`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaSelected"))]
    pub fn aria_selected(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaSelected`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaSelected"))]
    pub fn set_aria_selected(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaSetSize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaSetSize"))]
    pub fn aria_set_size(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaSetSize`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaSetSize"))]
    pub fn set_aria_set_size(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaSort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaSort"))]
    pub fn aria_sort(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaSort`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaSort"))]
    pub fn set_aria_sort(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaValueMax`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaValueMax"))]
    pub fn aria_value_max(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaValueMax`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaValueMax"))]
    pub fn set_aria_value_max(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaValueMin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaValueMin"))]
    pub fn aria_value_min(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaValueMin`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaValueMin"))]
    pub fn set_aria_value_min(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

impl Element {
    /// `Element.ariaValueNow`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaValueNow"))]
    pub fn aria_value_now(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaValueNow`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaValueNow"))]
    pub fn set_aria_value_now(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaValueText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ariaValueText"))]
    pub fn aria_value_text(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Element.ariaValueText`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ariaValueText"))]
    pub fn set_aria_value_text(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.ariaNotify`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaNotify`).
    #[cfg_attr(rydshift, rydshift::host(method = "ariaNotify"))]
    pub fn aria_notify(&self, feature: crate::features::ElementAriaNotify, announcement: &str) {
        let _ = (feature, announcement);
        match self.absent {}
    }

    /// `Element.ariaNotify`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaNotify`).
    #[cfg_attr(rydshift, rydshift::host(method = "ariaNotify"))]
    pub fn aria_notify_with_options(
        &self,
        feature: crate::features::ElementAriaNotify,
        announcement: &str,
        options: &AriaNotificationOptions,
    ) {
        let _ = (feature, announcement, options);
        match self.absent {}
    }
}
