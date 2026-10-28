// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl NavigateEvent {
    /// `new NavigateEvent(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.NavigateEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "NavigateEvent", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::NavigateEvent,
        type_: &str,
        event_init_dict: &NavigateEventInit,
    ) -> Result<NavigateEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `NavigateEvent.navigationType`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.navigationType`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "navigationType"))]
    pub fn navigation_type(&self) -> NavigationType {
        match self.absent {}
    }

    /// `NavigateEvent.destination`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.destination`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "destination"))]
    pub fn destination(&self) -> NavigationDestination {
        match self.absent {}
    }

    /// `NavigateEvent.canIntercept`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.canIntercept`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "canIntercept"))]
    pub fn can_intercept(
        &self,
        feature: crate::web::sys::features::NavigateEventCanIntercept,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `NavigateEvent.userInitiated`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.userInitiated`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "userInitiated"))]
    pub fn user_initiated(&self) -> bool {
        match self.absent {}
    }

    /// `NavigateEvent.hashChange`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.hashChange`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hashChange"))]
    pub fn hash_change(&self) -> bool {
        match self.absent {}
    }

    /// `NavigateEvent.signal`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.signal`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "signal"))]
    pub fn signal(&self) -> AbortSignal {
        match self.absent {}
    }

    /// `NavigateEvent.formData`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.formData`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "formData"))]
    pub fn form_data(&self) -> Option<FormData> {
        match self.absent {}
    }

    /// `NavigateEvent.downloadRequest`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.downloadRequest`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "downloadRequest"))]
    pub fn download_request(&self) -> Option<String> {
        match self.absent {}
    }

    /// `NavigateEvent.info`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.info`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "info"))]
    pub fn info(&self) -> JsValue {
        match self.absent {}
    }
}

impl NavigateEvent {
    /// `NavigateEvent.hasUAVisualTransition`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.hasUAVisualTransition`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hasUAVisualTransition"))]
    pub fn has_ua_visual_transition(
        &self,
        feature: crate::web::sys::features::NavigateEventHasUaVisualTransition,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `NavigateEvent.sourceElement`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.sourceElement`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sourceElement"))]
    pub fn source_element(
        &self,
        feature: crate::web::sys::features::NavigateEventSourceElement,
    ) -> Option<Element> {
        let _ = feature;
        match self.absent {}
    }

    /// `NavigateEvent.intercept`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.intercept`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "intercept", throws))]
    pub fn intercept(
        &self,
        feature: crate::web::sys::features::NavigateEventIntercept,
    ) -> Result<(), NavigateEventInterceptError> {
        let _ = feature;
        match self.absent {}
    }

    /// `NavigateEvent.intercept`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.intercept`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "intercept", throws))]
    pub fn intercept_with_options(
        &self,
        feature: crate::web::sys::features::NavigateEventIntercept,
        options: &NavigationInterceptOptions,
    ) -> Result<(), NavigateEventInterceptError> {
        let _ = (feature, options);
        match self.absent {}
    }

    /// `NavigateEvent.scroll`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.scroll`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scroll", throws))]
    pub fn scroll(
        &self,
        feature: crate::web::sys::features::NavigateEventScroll,
    ) -> Result<(), NavigateEventScrollError> {
        let _ = feature;
        match self.absent {}
    }
}
