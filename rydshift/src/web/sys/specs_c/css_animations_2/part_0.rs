// What `css-animations-2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl AnimationEvent {
    /// `AnimationEvent.animation`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AnimationEvent.animation`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "animation"))]
    pub fn animation(
        &self,
        feature: crate::web::sys::features::AnimationEventAnimation,
    ) -> Option<CssAnimation> {
        let _ = feature;
        match self.absent {}
    }
}

/// `CSSAnimation`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSAnimation).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSAnimation"))]
pub struct CssAnimation {
    pub(in crate::web::sys) parent: Animation,
}

impl std::ops::Deref for CssAnimation {
    type Target = Animation;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Animation {
        &self.parent
    }
}

impl Clone for CssAnimation {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssAnimation {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssAnimation {}

impl Handle for CssAnimation {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssAnimation {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSAnimation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssAnimation {
    /// `CSSAnimation.animationName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "animationName"))]
    pub fn animation_name(&self) -> String {
        match self.absent {}
    }
}
