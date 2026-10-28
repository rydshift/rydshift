// What `css-transitions-2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl TransitionEvent {
    /// `TransitionEvent.animation`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TransitionEvent.animation`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "animation"))]
    pub fn animation(
        &self,
        feature: crate::web::sys::features::TransitionEventAnimation,
    ) -> Option<CssTransition> {
        let _ = feature;
        match self.absent {}
    }
}

/// `CSSStartingStyleRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSStartingStyleRule).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStartingStyleRule`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSStartingStyleRule"))]
pub struct CssStartingStyleRule {
    pub(in crate::web::sys) parent: CssGroupingRule,
}

impl std::ops::Deref for CssStartingStyleRule {
    type Target = CssGroupingRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssGroupingRule {
        &self.parent
    }
}

impl Clone for CssStartingStyleRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssStartingStyleRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssStartingStyleRule {}

impl Handle for CssStartingStyleRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssStartingStyleRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSStartingStyleRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `CSSTransition`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSTransition).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSTransition"))]
pub struct CssTransition {
    pub(in crate::web::sys) parent: Animation,
}

impl std::ops::Deref for CssTransition {
    type Target = Animation;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Animation {
        &self.parent
    }
}

impl Clone for CssTransition {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssTransition {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssTransition {}

impl Handle for CssTransition {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssTransition {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSTransition"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssTransition {
    /// `CSSTransition.transitionProperty`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "transitionProperty"))]
    pub fn transition_property(&self) -> String {
        match self.absent {}
    }
}
