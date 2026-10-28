// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlElement {
    /// `HTMLElement.attachInternals`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "attachInternals", throws))]
    pub fn attach_internals(&self) -> Result<ElementInternals, NotSupportedError> {
        match self.absent {}
    }

    /// `HTMLElement.showPopover`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.showPopover`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "showPopover", throws))]
    pub fn show_popover(
        &self,
        feature: crate::web::sys::features::HtmlElementShowPopover,
    ) -> Result<(), HtmlElementShowPopoverError> {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLElement.showPopover`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.showPopover`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "showPopover", throws))]
    pub fn show_popover_with_options(
        &self,
        feature: crate::web::sys::features::HtmlElementShowPopover,
        options: &ShowPopoverOptions,
    ) -> Result<(), HtmlElementShowPopoverError> {
        let _ = (feature, options);
        match self.absent {}
    }

    /// `HTMLElement.hidePopover`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.hidePopover`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "hidePopover"))]
    pub fn hide_popover(&self, feature: crate::web::sys::features::HtmlElementHidePopover) {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLElement.togglePopover`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.togglePopover`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "togglePopover", throws))]
    pub fn toggle_popover(
        &self,
        feature: crate::web::sys::features::HtmlElementTogglePopover,
    ) -> Result<bool, HtmlElementTogglePopoverError> {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLElement.togglePopover`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.togglePopover`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "togglePopover", throws))]
    pub fn toggle_popover_with_options(
        &self,
        feature: crate::web::sys::features::HtmlElementTogglePopover,
        options: TogglePopoverOptionsOrBoolean,
    ) -> Result<bool, HtmlElementTogglePopoverError> {
        let _ = (feature, options);
        match self.absent {}
    }

    /// `HTMLElement.popover`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.popover`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "popover"))]
    pub fn popover(
        &self,
        feature: crate::web::sys::features::HtmlElementPopover,
    ) -> Option<String> {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLElement.popover`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.popover`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "popover", throws))]
    pub fn set_popover(
        &self,
        feature: crate::web::sys::features::HtmlElementPopover,
        value: Option<&str>,
    ) -> Result<(), JsError> {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLElement.onauxclick`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.auxclick_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onauxclick"))]
    pub fn onauxclick(&self, feature: crate::web::sys::features::HtmlElementOnauxclick) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLElement.onauxclick`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.auxclick_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onauxclick"))]
    pub fn set_onauxclick(
        &self,
        feature: crate::web::sys::features::HtmlElementOnauxclick,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
