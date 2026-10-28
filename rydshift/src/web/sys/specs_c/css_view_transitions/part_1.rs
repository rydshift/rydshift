// What `css-view-transitions` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ViewTransitionTypeSet {
    /// `ViewTransitionTypeSet.size`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransitionTypeSet.size`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `ViewTransitionTypeSet.has`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransitionTypeSet.has`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "has"))]
    pub fn has(&self, value: &str) -> bool {
        let _ = value;
        match self.absent {}
    }

    /// `ViewTransitionTypeSet.values`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransitionTypeSet.values`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "values"))]
    pub fn values(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `ViewTransitionTypeSet.add`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransitionTypeSet.add`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "add"))]
    pub fn add(&self, value: &str) -> ViewTransitionTypeSet {
        let _ = value;
        match self.absent {}
    }

    /// `ViewTransitionTypeSet.delete`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransitionTypeSet.delete`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "delete"))]
    pub fn delete(&self, value: &str) -> bool {
        let _ = value;
        match self.absent {}
    }

    /// `ViewTransitionTypeSet.clear`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransitionTypeSet.clear`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clear"))]
    pub fn clear(&self) {
        match self.absent {}
    }
}

/// `CSSViewTransitionRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSViewTransitionRule).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSViewTransitionRule`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSViewTransitionRule"))]
pub struct CssViewTransitionRule {
    pub(in crate::web::sys) parent: CssRule,
}

impl std::ops::Deref for CssViewTransitionRule {
    type Target = CssRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssRule {
        &self.parent
    }
}

impl Clone for CssViewTransitionRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssViewTransitionRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssViewTransitionRule {}

impl Handle for CssViewTransitionRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssViewTransitionRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSViewTransitionRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssViewTransitionRule {
    /// `CSSViewTransitionRule.navigation`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSViewTransitionRule.navigation`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "navigation"))]
    pub fn navigation(&self) -> String {
        match self.absent {}
    }

    /// `CSSViewTransitionRule.types`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSViewTransitionRule.types`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "types"))]
    pub fn types(&self) -> Vec<String> {
        match self.absent {}
    }
}

impl Document {
    /// `Document.startViewTransition`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.startViewTransition`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "startViewTransition"))]
    pub fn start_view_transition(
        &self,
        feature: crate::web::sys::features::DocumentStartViewTransition,
    ) -> ViewTransition {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.startViewTransition`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.startViewTransition`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "startViewTransition"))]
    pub fn start_view_transition_with_callback_options(
        &self,
        feature: crate::web::sys::features::DocumentStartViewTransition,
        callback_options: ViewTransitionUpdateCallbackOrStartViewTransitionOptions,
    ) -> ViewTransition {
        let _ = (feature, callback_options);
        match self.absent {}
    }

    /// `Document.activeViewTransition`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.activeViewTransition`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "activeViewTransition"))]
    pub fn active_view_transition(
        &self,
        feature: crate::web::sys::features::DocumentActiveViewTransition,
    ) -> Option<ViewTransition> {
        let _ = feature;
        match self.absent {}
    }
}
