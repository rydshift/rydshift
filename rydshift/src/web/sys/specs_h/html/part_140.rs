// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigation {
    /// `Navigation.entries`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.entries`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "entries"))]
    pub fn entries(&self) -> Vec<NavigationHistoryEntry> {
        match self.absent {}
    }

    /// `Navigation.currentEntry`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.currentEntry`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "currentEntry"))]
    pub fn current_entry(&self) -> Option<NavigationHistoryEntry> {
        match self.absent {}
    }

    /// `Navigation.updateCurrentEntry`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.updateCurrentEntry`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "updateCurrentEntry", throws))]
    pub fn update_current_entry(
        &self,
        options: &NavigationUpdateCurrentEntryOptions,
    ) -> Result<(), InvalidStateError> {
        let _ = options;
        match self.absent {}
    }

    /// `Navigation.transition`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.transition`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "transition"))]
    pub fn transition(&self) -> Option<NavigationTransition> {
        match self.absent {}
    }

    /// `Navigation.activation`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.activation`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "activation"))]
    pub fn activation(
        &self,
        feature: crate::web::sys::features::NavigationActivation,
    ) -> Option<NavigationActivation> {
        let _ = feature;
        match self.absent {}
    }

    /// `Navigation.canGoBack`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.canGoBack`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "canGoBack"))]
    pub fn can_go_back(&self) -> bool {
        match self.absent {}
    }

    /// `Navigation.canGoForward`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.canGoForward`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "canGoForward"))]
    pub fn can_go_forward(&self) -> bool {
        match self.absent {}
    }

    /// `Navigation.navigate`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.navigate`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "navigate", throws))]
    pub fn navigate(&self, url: &str) -> Result<NavigationResult, JsError> {
        let _ = url;
        match self.absent {}
    }

    /// `Navigation.navigate`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.navigate`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "navigate", throws))]
    pub fn navigate_with_options(
        &self,
        url: &str,
        options: &NavigationNavigateOptions,
    ) -> Result<NavigationResult, JsError> {
        let _ = (url, options);
        match self.absent {}
    }

    /// `Navigation.reload`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigation.reload`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reload", throws))]
    pub fn reload(&self) -> Result<NavigationResult, JsError> {
        match self.absent {}
    }
}
