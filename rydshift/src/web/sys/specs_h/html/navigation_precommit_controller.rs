// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `NavigationPrecommitController`: [MDN](https://developer.mozilla.org/docs/Web/API/NavigationPrecommitController).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.NavigationPrecommitController`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "NavigationPrecommitController")
)]
pub struct NavigationPrecommitController {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for NavigationPrecommitController {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NavigationPrecommitController {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NavigationPrecommitController {}

impl Handle for NavigationPrecommitController {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NavigationPrecommitController {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "NavigationPrecommitController")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl NavigationPrecommitController {
    /// `NavigationPrecommitController.redirect`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.NavigationPrecommitController.redirect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "redirect", throws))]
    pub fn redirect(&self, url: &str) -> Result<(), JsError> {
        let _ = url;
        match self.absent {}
    }

    /// `NavigationPrecommitController.redirect`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.NavigationPrecommitController.redirect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "redirect", throws))]
    pub fn redirect_with_options(
        &self,
        url: &str,
        options: &NavigationNavigateOptions,
    ) -> Result<(), JsError> {
        let _ = (url, options);
        match self.absent {}
    }

    /// `NavigationPrecommitController.addHandler`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.NavigationPrecommitController.addHandler`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addHandler", throws))]
    pub fn add_handler(
        &self,
        feature: crate::web::sys::features::NavigationPrecommitControllerAddHandler,
        handler: &JsFunction,
    ) -> Result<(), NavigationPrecommitControllerAddHandlerError> {
        let _ = (feature, handler);
        match self.absent {}
    }
}

/// `NavigationDestination`: [MDN](https://developer.mozilla.org/docs/Web/API/NavigationDestination).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationDestination`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "NavigationDestination"))]
pub struct NavigationDestination {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for NavigationDestination {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NavigationDestination {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NavigationDestination {}

impl Handle for NavigationDestination {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NavigationDestination {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "NavigationDestination"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl NavigationDestination {
    /// `NavigationDestination.url`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationDestination.url`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "url"))]
    pub fn url(&self) -> String {
        match self.absent {}
    }

    /// `NavigationDestination.key`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationDestination.key`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "key"))]
    pub fn key(&self) -> String {
        match self.absent {}
    }

    /// `NavigationDestination.id`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationDestination.id`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `NavigationDestination.index`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationDestination.index`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "index"))]
    pub fn index(&self) -> i64 {
        match self.absent {}
    }

    /// `NavigationDestination.sameDocument`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationDestination.sameDocument`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sameDocument"))]
    pub fn same_document(&self) -> bool {
        match self.absent {}
    }

    /// `NavigationDestination.getState`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationDestination.getState`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getState"))]
    pub fn get_state(&self) -> JsValue {
        match self.absent {}
    }
}
