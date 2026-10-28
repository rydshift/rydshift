// What `css-view-transitions` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Element {
    /// `Element.startViewTransition`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Element.startViewTransition`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "startViewTransition"))]
    pub fn start_view_transition(
        &self,
        feature: crate::web::sys::features::ElementStartViewTransition,
    ) -> ViewTransition {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.startViewTransition`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Element.startViewTransition`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "startViewTransition"))]
    pub fn start_view_transition_with_callback_options(
        &self,
        feature: crate::web::sys::features::ElementStartViewTransition,
        callback_options: ViewTransitionUpdateCallbackOrStartViewTransitionOptions,
    ) -> ViewTransition {
        let _ = (feature, callback_options);
        match self.absent {}
    }

    /// `Element.activeViewTransition`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Element.activeViewTransition`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "activeViewTransition"))]
    pub fn active_view_transition(
        &self,
        feature: crate::web::sys::features::ElementActiveViewTransition,
    ) -> Option<ViewTransition> {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `StartViewTransitionOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct StartViewTransitionOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "update"))]
    pub update: Option<Option<JsFunction>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "types"))]
    pub types: Option<Option<Vec<String>>>,
}
