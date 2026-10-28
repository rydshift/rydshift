// What `geolocation-element` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLGeolocationElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLGeolocationElement).
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLGeolocationElement"))]
pub struct HtmlGeolocationElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlGeolocationElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlGeolocationElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlGeolocationElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlGeolocationElement {}

impl Handle for HtmlGeolocationElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlGeolocationElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLGeolocationElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlGeolocationElement {
    /// `HTMLGeolocationElement.position`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement.position`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "position"))]
    pub fn position(&self) -> Option<GeolocationPosition> {
        match self.absent {}
    }

    /// `HTMLGeolocationElement.error`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement.error`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "error"))]
    pub fn error(&self) -> Option<GeolocationPositionError> {
        match self.absent {}
    }

    /// `HTMLGeolocationElement.autolocate`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement.autolocate`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "autolocate"))]
    pub fn autolocate(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLGeolocationElement.autolocate`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement.autolocate`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "autolocate"))]
    pub fn set_autolocate(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLGeolocationElement.watch`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement.watch`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "watch"))]
    pub fn watch(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLGeolocationElement.watch`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement.watch`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "watch"))]
    pub fn set_watch(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLGeolocationElement.onlocation`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement.location_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onlocation"))]
    pub fn onlocation(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLGeolocationElement.onlocation`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement.location_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onlocation"))]
    pub fn set_onlocation(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLGeolocationElement.isValid`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement.isValid`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isValid"))]
    pub fn is_valid(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLGeolocationElement.invalidReason`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement.invalidReason`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "invalidReason"))]
    pub fn invalid_reason(&self) -> ActivationBlockersMixinBlockerReason {
        match self.absent {}
    }
}
