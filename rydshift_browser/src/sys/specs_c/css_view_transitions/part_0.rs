// What `css-view-transitions` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.startViewTransition`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.startViewTransition`).
    #[cfg_attr(rydshift, rydshift::host(method = "startViewTransition"))]
    pub fn start_view_transition(
        &self,
        feature: crate::features::DocumentStartViewTransition,
    ) -> ViewTransition {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.startViewTransition`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.startViewTransition`).
    #[cfg_attr(rydshift, rydshift::host(method = "startViewTransition"))]
    pub fn start_view_transition_with_callback_options(
        &self,
        feature: crate::features::DocumentStartViewTransition,
        callback_options: ViewTransitionUpdateCallbackOrStartViewTransitionOptions,
    ) -> ViewTransition {
        let _ = (feature, callback_options);
        match self.absent {}
    }

    /// `Document.activeViewTransition`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.activeViewTransition`).
    #[cfg_attr(rydshift, rydshift::host(getter = "activeViewTransition"))]
    pub fn active_view_transition(
        &self,
        feature: crate::features::DocumentActiveViewTransition,
    ) -> Option<ViewTransition> {
        let _ = feature;
        match self.absent {}
    }
}

impl Element {
    /// `Element.startViewTransition`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Element.startViewTransition`).
    #[cfg_attr(rydshift, rydshift::host(method = "startViewTransition"))]
    pub fn start_view_transition(
        &self,
        feature: crate::features::ElementStartViewTransition,
    ) -> ViewTransition {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.startViewTransition`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Element.startViewTransition`).
    #[cfg_attr(rydshift, rydshift::host(method = "startViewTransition"))]
    pub fn start_view_transition_with_callback_options(
        &self,
        feature: crate::features::ElementStartViewTransition,
        callback_options: ViewTransitionUpdateCallbackOrStartViewTransitionOptions,
    ) -> ViewTransition {
        let _ = (feature, callback_options);
        match self.absent {}
    }

    /// `Element.activeViewTransition`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Element.activeViewTransition`).
    #[cfg_attr(rydshift, rydshift::host(getter = "activeViewTransition"))]
    pub fn active_view_transition(
        &self,
        feature: crate::features::ElementActiveViewTransition,
    ) -> Option<ViewTransition> {
        let _ = feature;
        match self.absent {}
    }
}

/// `ViewTransition`: [MDN](https://developer.mozilla.org/docs/Web/API/ViewTransition).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransition`).
#[cfg_attr(rydshift, rydshift::host(interface = "ViewTransition"))]
pub struct ViewTransition {
    pub(in crate::sys) absent: Absent,
}

impl Clone for ViewTransition {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ViewTransition {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ViewTransition {}

impl Handle for ViewTransition {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ViewTransition {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ViewTransition"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ViewTransition {
    /// `ViewTransition.updateCallbackDone`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransition.updateCallbackDone`).
    #[cfg_attr(
        rydshift,
        rydshift::host(getter = "updateCallbackDone", throws, promise)
    )]
    pub fn update_callback_done(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `ViewTransition.ready`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransition.ready`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ready", throws, promise))]
    pub fn ready(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `ViewTransition.finished`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransition.finished`).
    #[cfg_attr(rydshift, rydshift::host(getter = "finished", throws, promise))]
    pub fn finished(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `ViewTransition.skipTransition`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransition.skipTransition`).
    #[cfg_attr(rydshift, rydshift::host(method = "skipTransition"))]
    pub fn skip_transition(&self) {
        match self.absent {}
    }

    /// `ViewTransition.types`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransition.types`).
    #[cfg_attr(rydshift, rydshift::host(getter = "types"))]
    pub fn types(&self, feature: crate::features::ViewTransitionTypes) -> ViewTransitionTypeSet {
        let _ = feature;
        match self.absent {}
    }

    /// `ViewTransition.transitionRoot`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ViewTransition.transitionRoot`).
    #[cfg_attr(rydshift, rydshift::host(getter = "transitionRoot"))]
    pub fn transition_root(
        &self,
        feature: crate::features::ViewTransitionTransitionRoot,
    ) -> Element {
        let _ = feature;
        match self.absent {}
    }
}
