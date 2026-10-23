// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlInputElement {
    /// `HTMLInputElement.useMap`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.useMap`).
    #[cfg_attr(rydshift, rydshift::host(getter = "useMap"))]
    pub fn use_map(&self) -> String {
        match self.absent {}
    }

    /// `HTMLInputElement.useMap`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.useMap`).
    #[cfg_attr(rydshift, rydshift::host(setter = "useMap"))]
    pub fn set_use_map(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.popoverTargetElement`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.popoverTargetElement`).
    #[cfg_attr(rydshift, rydshift::host(getter = "popoverTargetElement"))]
    pub fn popover_target_element(
        &self,
        feature: crate::features::HtmlInputElementPopoverTargetElement,
    ) -> Option<Element> {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLInputElement.popoverTargetElement`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.popoverTargetElement`).
    #[cfg_attr(rydshift, rydshift::host(setter = "popoverTargetElement"))]
    pub fn set_popover_target_element(
        &self,
        feature: crate::features::HtmlInputElementPopoverTargetElement,
        value: Option<&Element>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLInputElement.popoverTargetAction`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.popoverTargetAction`).
    #[cfg_attr(rydshift, rydshift::host(getter = "popoverTargetAction"))]
    pub fn popover_target_action(
        &self,
        feature: crate::features::HtmlInputElementPopoverTargetAction,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLInputElement.popoverTargetAction`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.popoverTargetAction`).
    #[cfg_attr(rydshift, rydshift::host(setter = "popoverTargetAction"))]
    pub fn set_popover_target_action(
        &self,
        feature: crate::features::HtmlInputElementPopoverTargetAction,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `HTMLButtonElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLButtonElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLButtonElement"))]
pub struct HtmlButtonElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlButtonElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlButtonElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlButtonElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlButtonElement {}

impl Handle for HtmlButtonElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlButtonElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLButtonElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
