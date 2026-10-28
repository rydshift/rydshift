// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigation {
    /// `Navigation.reload`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.reload`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reload", throws))]
    pub fn reload_with_options(
        &self,
        options: &NavigationReloadOptions,
    ) -> Result<NavigationResult, JsError> {
        let _ = options;
        match self.absent {}
    }

    /// `Navigation.traverseTo`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.traverseTo`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "traverseTo", throws))]
    pub fn traverse_to(&self, key: &str) -> Result<NavigationResult, JsError> {
        let _ = key;
        match self.absent {}
    }

    /// `Navigation.traverseTo`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.traverseTo`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "traverseTo", throws))]
    pub fn traverse_to_with_options(
        &self,
        key: &str,
        options: &NavigationOptions,
    ) -> Result<NavigationResult, JsError> {
        let _ = (key, options);
        match self.absent {}
    }

    /// `Navigation.back`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.back`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "back", throws))]
    pub fn back(&self) -> Result<NavigationResult, JsError> {
        match self.absent {}
    }

    /// `Navigation.back`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.back`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "back", throws))]
    pub fn back_with_options(
        &self,
        options: &NavigationOptions,
    ) -> Result<NavigationResult, JsError> {
        let _ = options;
        match self.absent {}
    }

    /// `Navigation.forward`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.forward`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "forward", throws))]
    pub fn forward(&self) -> Result<NavigationResult, JsError> {
        match self.absent {}
    }

    /// `Navigation.forward`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.forward`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "forward", throws))]
    pub fn forward_with_options(
        &self,
        options: &NavigationOptions,
    ) -> Result<NavigationResult, JsError> {
        let _ = options;
        match self.absent {}
    }

    /// `Navigation.onnavigate`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.navigate_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onnavigate"))]
    pub fn onnavigate(&self) -> JsValue {
        match self.absent {}
    }

    /// `Navigation.onnavigate`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.navigate_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onnavigate"))]
    pub fn set_onnavigate(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Navigation.onnavigatesuccess`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.navigatesuccess_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onnavigatesuccess"))]
    pub fn onnavigatesuccess(&self) -> JsValue {
        match self.absent {}
    }
}

impl Navigation {
    /// `Navigation.onnavigatesuccess`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.navigatesuccess_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onnavigatesuccess"))]
    pub fn set_onnavigatesuccess(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Navigation.onnavigateerror`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.navigateerror_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onnavigateerror"))]
    pub fn onnavigateerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `Navigation.onnavigateerror`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.navigateerror_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onnavigateerror"))]
    pub fn set_onnavigateerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Navigation.oncurrententrychange`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.currententrychange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oncurrententrychange"))]
    pub fn oncurrententrychange(&self) -> JsValue {
        match self.absent {}
    }

    /// `Navigation.oncurrententrychange`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.currententrychange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oncurrententrychange"))]
    pub fn set_oncurrententrychange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
