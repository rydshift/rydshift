// What `web-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Animation {
    /// `Animation.onremove`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onremove"))]
    pub fn onremove(&self) -> JsValue {
        match self.absent {}
    }

    /// `Animation.onremove`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onremove"))]
    pub fn set_onremove(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Animation.cancel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "cancel"))]
    pub fn cancel(&self) {
        match self.absent {}
    }

    /// `Animation.finish`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "finish", throws))]
    pub fn finish(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `Animation.play`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "play", throws))]
    pub fn play(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `Animation.pause`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "pause", throws))]
    pub fn pause(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `Animation.updatePlaybackRate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "updatePlaybackRate"))]
    pub fn update_playback_rate(&self, playback_rate: f64) {
        let _ = playback_rate;
        match self.absent {}
    }

    /// `Animation.reverse`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reverse", throws))]
    pub fn reverse(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `Animation.persist`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "persist"))]
    pub fn persist(&self) {
        match self.absent {}
    }

    /// `Animation.commitStyles`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "commitStyles"))]
    pub fn commit_styles(&self) {
        match self.absent {}
    }
}

/// `AnimationEffect`: [MDN](https://developer.mozilla.org/docs/Web/API/AnimationEffect).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AnimationEffect"))]
pub struct AnimationEffect {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for AnimationEffect {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AnimationEffect {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AnimationEffect {}

impl Handle for AnimationEffect {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AnimationEffect {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AnimationEffect"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AnimationEffect {
    /// `AnimationEffect.getTiming`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getTiming"))]
    pub fn get_timing(&self) -> EffectTiming {
        match self.absent {}
    }

    /// `AnimationEffect.getComputedTiming`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getComputedTiming"))]
    pub fn get_computed_timing(&self) -> ComputedEffectTiming {
        match self.absent {}
    }

    /// `AnimationEffect.updateTiming`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "updateTiming", throws))]
    pub fn update_timing(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `AnimationEffect.updateTiming`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "updateTiming", throws))]
    pub fn update_timing_with_timing(&self, timing: &OptionalEffectTiming) -> Result<(), JsError> {
        let _ = timing;
        match self.absent {}
    }
}

/// `KeyframeEffect`: [MDN](https://developer.mozilla.org/docs/Web/API/KeyframeEffect).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "KeyframeEffect"))]
pub struct KeyframeEffect {
    pub(in crate::web::sys) parent: AnimationEffect,
}

impl std::ops::Deref for KeyframeEffect {
    type Target = AnimationEffect;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AnimationEffect {
        &self.parent
    }
}

impl Clone for KeyframeEffect {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for KeyframeEffect {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for KeyframeEffect {}

impl Handle for KeyframeEffect {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for KeyframeEffect {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "KeyframeEffect"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
