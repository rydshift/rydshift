// What `css-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `AnimationEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/AnimationEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "AnimationEvent"))]
pub struct AnimationEvent {
    pub(in crate::sys) parent: Event,
}

impl std::ops::Deref for AnimationEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for AnimationEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AnimationEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AnimationEvent {}

impl Handle for AnimationEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AnimationEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "AnimationEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AnimationEvent {
    /// `new AnimationEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "AnimationEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<AnimationEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new AnimationEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "AnimationEvent", throws))]
    pub fn new_with_animation_event_init_dict(
        scope: &Window,
        type_: &str,
        animation_event_init_dict: &AnimationEventInit,
    ) -> Result<AnimationEvent, JsError> {
        let _ = (type_, animation_event_init_dict);
        match scope.absent {}
    }

    /// `AnimationEvent.animationName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "animationName"))]
    pub fn animation_name(&self) -> String {
        match self.absent {}
    }

    /// `AnimationEvent.elapsedTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "elapsedTime"))]
    pub fn elapsed_time(&self) -> f64 {
        match self.absent {}
    }

    /// `AnimationEvent.pseudoElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "pseudoElement"))]
    pub fn pseudo_element(&self) -> String {
        match self.absent {}
    }
}

/// `CSSKeyframeRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSKeyframeRule).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "CSSKeyframeRule"))]
pub struct CssKeyframeRule {
    pub(in crate::sys) parent: CssRule,
}

impl std::ops::Deref for CssKeyframeRule {
    type Target = CssRule;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &CssRule {
        &self.parent
    }
}

impl Clone for CssKeyframeRule {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssKeyframeRule {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssKeyframeRule {}

impl Handle for CssKeyframeRule {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssKeyframeRule {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSKeyframeRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssKeyframeRule {
    /// `CSSKeyframeRule.keyText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "keyText"))]
    pub fn key_text(&self) -> String {
        match self.absent {}
    }

    /// `CSSKeyframeRule.keyText`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "keyText"))]
    pub fn set_key_text(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSKeyframeRule.style`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "style"))]
    pub fn style(&self) -> CssStyleDeclaration {
        match self.absent {}
    }
}

/// `CSSKeyframesRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSKeyframesRule).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "CSSKeyframesRule"))]
pub struct CssKeyframesRule {
    pub(in crate::sys) parent: CssRule,
}

impl std::ops::Deref for CssKeyframesRule {
    type Target = CssRule;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &CssRule {
        &self.parent
    }
}

impl Clone for CssKeyframesRule {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssKeyframesRule {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssKeyframesRule {}

impl Handle for CssKeyframesRule {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssKeyframesRule {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSKeyframesRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
