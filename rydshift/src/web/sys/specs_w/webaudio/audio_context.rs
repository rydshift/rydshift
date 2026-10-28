// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `AudioContext`: [MDN](https://developer.mozilla.org/docs/Web/API/AudioContext).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AudioContext"))]
pub struct AudioContext {
    pub(in crate::web::sys) parent: BaseAudioContext,
}

impl std::ops::Deref for AudioContext {
    type Target = BaseAudioContext;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &BaseAudioContext {
        &self.parent
    }
}

impl Clone for AudioContext {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AudioContext {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AudioContext {}

impl Handle for AudioContext {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AudioContext {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AudioContext"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AudioContext {
    /// `new AudioContext(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "AudioContext"))]
    pub fn new(scope: &Window) -> AudioContext {
        match scope.absent {}
    }

    /// `new AudioContext(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "AudioContext"))]
    pub fn new_with_context_options(
        scope: &Window,
        context_options: &AudioContextOptions,
    ) -> AudioContext {
        let _ = context_options;
        match scope.absent {}
    }

    /// `AudioContext.baseLatency`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "baseLatency"))]
    pub fn base_latency(&self) -> f64 {
        match self.absent {}
    }

    /// `AudioContext.outputLatency`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioContext.outputLatency`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "outputLatency"))]
    pub fn output_latency(
        &self,
        feature: crate::web::sys::features::AudioContextOutputLatency,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `AudioContext.sinkId`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.AudioContext.sinkId`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sinkId"))]
    pub fn sink_id(
        &self,
        feature: crate::web::sys::features::AudioContextSinkId,
    ) -> StringOrAudioSinkInfo {
        let _ = feature;
        match self.absent {}
    }

    /// `AudioContext.onsinkchange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.AudioContext.sinkchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onsinkchange"))]
    pub fn onsinkchange(
        &self,
        feature: crate::web::sys::features::AudioContextOnsinkchange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `AudioContext.onsinkchange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.AudioContext.sinkchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onsinkchange"))]
    pub fn set_onsinkchange(
        &self,
        feature: crate::web::sys::features::AudioContextOnsinkchange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `AudioContext.onerror`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.AudioContext.error_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onerror"))]
    pub fn onerror(&self, feature: crate::web::sys::features::AudioContextOnerror) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `AudioContext.onerror`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.AudioContext.error_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onerror"))]
    pub fn set_onerror(
        &self,
        feature: crate::web::sys::features::AudioContextOnerror,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `AudioContext.playbackStats`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.AudioContext.playbackStats`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "playbackStats"))]
    pub fn playback_stats(
        &self,
        feature: crate::web::sys::features::AudioContextPlaybackStats,
    ) -> AudioPlaybackStats {
        let _ = feature;
        match self.absent {}
    }
}
