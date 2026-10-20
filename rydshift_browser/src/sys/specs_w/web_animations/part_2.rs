// What `web-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Animation {
    /// `Animation.onremove`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onremove"))]
    pub fn onremove(&self) -> JsValue {
        match self.absent {}
    }

    /// `Animation.onremove`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onremove"))]
    pub fn set_onremove(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Animation.cancel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "cancel"))]
    pub fn cancel(&self) {
        match self.absent {}
    }

    /// `Animation.finish`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "finish", throws))]
    pub fn finish(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `Animation.play`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "play", throws))]
    pub fn play(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `Animation.pause`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "pause", throws))]
    pub fn pause(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `Animation.updatePlaybackRate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "updatePlaybackRate"))]
    pub fn update_playback_rate(&self, playback_rate: f64) {
        let _ = playback_rate;
        match self.absent {}
    }

    /// `Animation.reverse`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "reverse", throws))]
    pub fn reverse(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `Animation.persist`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "persist"))]
    pub fn persist(&self) {
        match self.absent {}
    }

    /// `Animation.commitStyles`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "commitStyles"))]
    pub fn commit_styles(&self) {
        match self.absent {}
    }
}

/// `AnimationEffect`: [MDN](https://developer.mozilla.org/docs/Web/API/AnimationEffect).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "AnimationEffect"))]
pub struct AnimationEffect {
    pub(in crate::sys) absent: Absent,
}

impl Clone for AnimationEffect {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AnimationEffect {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AnimationEffect {}

impl Handle for AnimationEffect {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AnimationEffect {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "AnimationEffect"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AnimationEffect {
    /// `AnimationEffect.getTiming`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getTiming"))]
    pub fn get_timing(&self) -> EffectTiming {
        match self.absent {}
    }

    /// `AnimationEffect.getComputedTiming`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getComputedTiming"))]
    pub fn get_computed_timing(&self) -> ComputedEffectTiming {
        match self.absent {}
    }

    /// `AnimationEffect.updateTiming`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "updateTiming", throws))]
    pub fn update_timing(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `AnimationEffect.updateTiming`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "updateTiming", throws))]
    pub fn update_timing_with_timing(&self, timing: &OptionalEffectTiming) -> Result<(), JsError> {
        let _ = timing;
        match self.absent {}
    }
}

/// `KeyframeEffect`: [MDN](https://developer.mozilla.org/docs/Web/API/KeyframeEffect).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "KeyframeEffect"))]
pub struct KeyframeEffect {
    pub(in crate::sys) parent: AnimationEffect,
}

impl std::ops::Deref for KeyframeEffect {
    type Target = AnimationEffect;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &AnimationEffect {
        &self.parent
    }
}

impl Clone for KeyframeEffect {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for KeyframeEffect {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for KeyframeEffect {}

impl Handle for KeyframeEffect {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for KeyframeEffect {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "KeyframeEffect"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
