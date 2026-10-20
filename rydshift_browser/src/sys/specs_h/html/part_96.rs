// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlDetailsElement {
    /// `HTMLDetailsElement.name`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLDetailsElement.name`).
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self, feature: crate::features::HtmlDetailsElementName) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLDetailsElement.name`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLDetailsElement.name`).
    #[cfg_attr(rydshift, rydshift::host(setter = "name"))]
    pub fn set_name(&self, feature: crate::features::HtmlDetailsElementName, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLDetailsElement.open`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "open"))]
    pub fn open(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLDetailsElement.open`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "open"))]
    pub fn set_open(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLDialogElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLDialogElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLDialogElement"))]
pub struct HtmlDialogElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlDialogElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlDialogElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlDialogElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlDialogElement {}

impl Handle for HtmlDialogElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlDialogElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLDialogElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlDialogElement {
    /// `HTMLDialogElement.open`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "open"))]
    pub fn open(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLDialogElement.open`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "open"))]
    pub fn set_open(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLDialogElement.returnValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "returnValue"))]
    pub fn return_value(&self) -> String {
        match self.absent {}
    }

    /// `HTMLDialogElement.returnValue`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "returnValue"))]
    pub fn set_return_value(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLDialogElement.closedBy`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.HTMLDialogElement.closedBy`).
    #[cfg_attr(rydshift, rydshift::host(getter = "closedBy"))]
    pub fn closed_by(&self, feature: crate::features::HtmlDialogElementClosedBy) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLDialogElement.closedBy`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.HTMLDialogElement.closedBy`).
    #[cfg_attr(rydshift, rydshift::host(setter = "closedBy"))]
    pub fn set_closed_by(&self, feature: crate::features::HtmlDialogElementClosedBy, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLDialogElement.show`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "show", throws))]
    pub fn show(&self) -> Result<(), InvalidStateError> {
        match self.absent {}
    }

    /// `HTMLDialogElement.showModal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "showModal", throws))]
    pub fn show_modal(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `HTMLDialogElement.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "close"))]
    pub fn close(&self) {
        match self.absent {}
    }

    /// `HTMLDialogElement.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "close"))]
    pub fn close_with_return_value(&self, return_value: &str) {
        let _ = return_value;
        match self.absent {}
    }
}

impl HtmlDialogElement {
    /// `HTMLDialogElement.requestClose`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLDialogElement.requestClose`).
    #[cfg_attr(rydshift, rydshift::host(method = "requestClose"))]
    pub fn request_close(&self, feature: crate::features::HtmlDialogElementRequestClose) {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLDialogElement.requestClose`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLDialogElement.requestClose`).
    #[cfg_attr(rydshift, rydshift::host(method = "requestClose"))]
    pub fn request_close_with_return_value(
        &self,
        feature: crate::features::HtmlDialogElementRequestClose,
        return_value: &str,
    ) {
        let _ = (feature, return_value);
        match self.absent {}
    }
}
