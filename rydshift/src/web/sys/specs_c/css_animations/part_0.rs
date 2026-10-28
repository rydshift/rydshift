// What `css-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgElement {
    /// `SVGElement.onanimationstart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onanimationstart"))]
    pub fn onanimationstart(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onanimationstart`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onanimationstart"))]
    pub fn set_onanimationstart(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.onanimationiteration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onanimationiteration"))]
    pub fn onanimationiteration(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onanimationiteration`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onanimationiteration"))]
    pub fn set_onanimationiteration(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.onanimationend`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onanimationend"))]
    pub fn onanimationend(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onanimationend`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onanimationend"))]
    pub fn set_onanimationend(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.onanimationcancel`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Element.animationcancel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onanimationcancel"))]
    pub fn onanimationcancel(
        &self,
        feature: crate::web::sys::features::SvgElementOnanimationcancel,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGElement.onanimationcancel`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Element.animationcancel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onanimationcancel"))]
    pub fn set_onanimationcancel(
        &self,
        feature: crate::web::sys::features::SvgElementOnanimationcancel,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `AnimationEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/AnimationEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AnimationEvent"))]
pub struct AnimationEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for AnimationEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for AnimationEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AnimationEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AnimationEvent {}

impl Handle for AnimationEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AnimationEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AnimationEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AnimationEvent {
    /// `new AnimationEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "AnimationEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<AnimationEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new AnimationEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "AnimationEvent", throws))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "animationName"))]
    pub fn animation_name(&self) -> String {
        match self.absent {}
    }

    /// `AnimationEvent.elapsedTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "elapsedTime"))]
    pub fn elapsed_time(&self) -> f64 {
        match self.absent {}
    }

    /// `AnimationEvent.pseudoElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pseudoElement"))]
    pub fn pseudo_element(&self) -> String {
        match self.absent {}
    }
}

/// `CSSKeyframeRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSKeyframeRule).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSKeyframeRule"))]
pub struct CssKeyframeRule {
    pub(in crate::web::sys) parent: CssRule,
}

impl std::ops::Deref for CssKeyframeRule {
    type Target = CssRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssRule {
        &self.parent
    }
}

impl Clone for CssKeyframeRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssKeyframeRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssKeyframeRule {}

impl Handle for CssKeyframeRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssKeyframeRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSKeyframeRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
