// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl History {
    /// `History.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length", throws))]
    pub fn length(&self) -> Result<u32, SecurityError> {
        match self.absent {}
    }

    /// `History.scrollRestoration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scrollRestoration", throws))]
    pub fn scroll_restoration(&self) -> Result<ScrollRestoration, SecurityError> {
        match self.absent {}
    }

    /// `History.scrollRestoration`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "scrollRestoration", throws))]
    pub fn set_scroll_restoration(&self, value: ScrollRestoration) -> Result<(), SecurityError> {
        let _ = value;
        match self.absent {}
    }

    /// `History.state`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "state", throws))]
    pub fn state(&self) -> Result<JsValue, SecurityError> {
        match self.absent {}
    }

    /// `History.go`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "go", throws))]
    pub fn go(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `History.go`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "go", throws))]
    pub fn go_with_delta(&self, delta: i32) -> Result<(), JsError> {
        let _ = delta;
        match self.absent {}
    }

    /// `History.back`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "back", throws))]
    pub fn back(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `History.forward`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "forward", throws))]
    pub fn forward(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `History.pushState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "pushState", throws))]
    pub fn push_state(&self, data: &JsValue, unused: &str) -> Result<(), JsError> {
        let _ = (data, unused);
        match self.absent {}
    }

    /// `History.pushState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "pushState", throws))]
    pub fn push_state_with_url(
        &self,
        data: &JsValue,
        unused: &str,
        url: Option<&str>,
    ) -> Result<(), JsError> {
        let _ = (data, unused, url);
        match self.absent {}
    }
}

impl History {
    /// `History.replaceState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "replaceState", throws))]
    pub fn replace_state(&self, data: &JsValue, unused: &str) -> Result<(), JsError> {
        let _ = (data, unused);
        match self.absent {}
    }

    /// `History.replaceState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "replaceState", throws))]
    pub fn replace_state_with_url(
        &self,
        data: &JsValue,
        unused: &str,
        url: Option<&str>,
    ) -> Result<(), JsError> {
        let _ = (data, unused, url);
        match self.absent {}
    }
}

/// `Navigation`: [MDN](https://developer.mozilla.org/docs/Web/API/Navigation).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Navigation"))]
pub struct Navigation {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for Navigation {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for Navigation {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Navigation {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Navigation {}

impl Handle for Navigation {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Navigation {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Navigation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
