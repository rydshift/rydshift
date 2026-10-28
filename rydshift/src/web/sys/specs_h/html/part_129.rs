// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Origin {
    /// `new Origin(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Origin.Origin`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Origin"))]
    pub fn new(scope: &Global, feature: crate::web::sys::features::Origin) -> Origin {
        let _ = feature;
        match scope.absent {}
    }

    /// `Origin.from`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Origin.from_static`).
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "Origin.from", throws))]
    pub fn from(
        scope: &Global,
        feature: crate::web::sys::features::Origin,
        value: &JsValue,
    ) -> Result<Origin, TypeError> {
        let _ = (feature, value);
        match scope.absent {}
    }

    /// `Origin.opaque`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Origin.opaque`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "opaque"))]
    pub fn opaque(&self) -> bool {
        match self.absent {}
    }

    /// `Origin.isSameOrigin`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Origin.isSameOrigin`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isSameOrigin"))]
    pub fn is_same_origin(&self, other: &Origin) -> bool {
        let _ = other;
        match self.absent {}
    }

    /// `Origin.isSameSite`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Origin.isSameSite`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isSameSite"))]
    pub fn is_same_site(&self, other: &Origin) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `Window`: [MDN](https://developer.mozilla.org/docs/Web/API/Window).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Window"))]
pub struct Window {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for Window {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for Window {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Window {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Window {}

impl Handle for Window {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Window {
    /// The scope as what every global scope has.
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    pub fn as_global(&self) -> &Global {
        match self.absent {}
    }
}

impl Interface for Window {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Window"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Window {
    /// `Window.document`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "document"))]
    pub fn document(&self) -> Document {
        match self.absent {}
    }

    /// `Window.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `Window.name`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "name"))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.location`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "location"))]
    pub fn location(&self) -> Location {
        match self.absent {}
    }

    /// `Window.history`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "history", throws))]
    pub fn history(&self) -> Result<History, JsError> {
        match self.absent {}
    }

    /// `Window.navigation`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.navigation`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "navigation"))]
    pub fn navigation(&self, feature: crate::web::sys::features::WindowNavigation) -> Navigation {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.customElements`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "customElements"))]
    pub fn custom_elements(&self) -> CustomElementRegistry {
        match self.absent {}
    }

    /// `Window.locationbar`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "locationbar", throws))]
    pub fn locationbar(&self) -> Result<BarProp, JsError> {
        match self.absent {}
    }

    /// `Window.menubar`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "menubar", throws))]
    pub fn menubar(&self) -> Result<BarProp, JsError> {
        match self.absent {}
    }

    /// `Window.personalbar`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "personalbar", throws))]
    pub fn personalbar(&self) -> Result<BarProp, JsError> {
        match self.absent {}
    }
}
