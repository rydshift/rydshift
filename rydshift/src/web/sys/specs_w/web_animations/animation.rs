// What `web-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Animation`: [MDN](https://developer.mozilla.org/docs/Web/API/Animation).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Animation"))]
pub struct Animation {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for Animation {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for Animation {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Animation {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Animation {}

impl Handle for Animation {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Animation {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Animation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Animation {
    /// `new Animation(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Animation", throws))]
    pub fn new(scope: &Window) -> Result<Animation, JsError> {
        match scope.absent {}
    }

    /// `new Animation(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Animation", throws))]
    pub fn new_with_effect(
        scope: &Window,
        effect: Option<&AnimationEffect>,
    ) -> Result<Animation, JsError> {
        let _ = effect;
        match scope.absent {}
    }

    /// `new Animation(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Animation", throws))]
    pub fn new_with_effect_and_timeline(
        scope: &Window,
        effect: Option<&AnimationEffect>,
        timeline: Option<&AnimationTimeline>,
    ) -> Result<Animation, JsError> {
        let _ = (effect, timeline);
        match scope.absent {}
    }

    /// `Animation.id`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `Animation.id`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "id"))]
    pub fn set_id(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Animation.effect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "effect"))]
    pub fn effect(&self) -> Option<AnimationEffect> {
        match self.absent {}
    }

    /// `Animation.effect`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "effect"))]
    pub fn set_effect(&self, value: Option<&AnimationEffect>) {
        let _ = value;
        match self.absent {}
    }

    /// `Animation.timeline`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "timeline"))]
    pub fn timeline(&self) -> Option<AnimationTimeline> {
        match self.absent {}
    }

    /// `Animation.timeline`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "timeline"))]
    pub fn set_timeline(&self, value: Option<&AnimationTimeline>) {
        let _ = value;
        match self.absent {}
    }

    /// `Animation.playbackRate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "playbackRate"))]
    pub fn playback_rate(&self) -> f64 {
        match self.absent {}
    }
}

impl Animation {
    /// `Animation.playbackRate`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "playbackRate"))]
    pub fn set_playback_rate(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `Animation.playState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "playState"))]
    pub fn play_state(&self) -> AnimationPlayState {
        match self.absent {}
    }

    /// `Animation.replaceState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "replaceState"))]
    pub fn replace_state(&self) -> AnimationReplaceState {
        match self.absent {}
    }

    /// `Animation.pending`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pending"))]
    pub fn pending(&self) -> bool {
        match self.absent {}
    }

    /// `Animation.ready`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ready", throws, promise))]
    pub fn ready(&self) -> Promised<Result<Animation, JsError>> {
        match self.absent {}
    }

    /// `Animation.finished`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "finished", throws, promise))]
    pub fn finished(&self) -> Promised<Result<Animation, JsError>> {
        match self.absent {}
    }

    /// `Animation.onfinish`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onfinish"))]
    pub fn onfinish(&self) -> JsValue {
        match self.absent {}
    }

    /// `Animation.onfinish`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onfinish"))]
    pub fn set_onfinish(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Animation.oncancel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oncancel"))]
    pub fn oncancel(&self) -> JsValue {
        match self.absent {}
    }

    /// `Animation.oncancel`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oncancel"))]
    pub fn set_oncancel(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
