// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `AudioProcessingEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/AudioProcessingEvent).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioProcessingEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AudioProcessingEvent"))]
pub struct AudioProcessingEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for AudioProcessingEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for AudioProcessingEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AudioProcessingEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AudioProcessingEvent {}

impl Handle for AudioProcessingEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AudioProcessingEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AudioProcessingEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AudioProcessingEvent {
    /// `new AudioProcessingEvent(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioProcessingEvent.AudioProcessingEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "AudioProcessingEvent"))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::AudioProcessingEvent,
        type_: &str,
        event_init_dict: &AudioProcessingEventInit,
    ) -> AudioProcessingEvent {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `AudioProcessingEvent.playbackTime`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioProcessingEvent.playbackTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "playbackTime"))]
    pub fn playback_time(&self) -> f64 {
        match self.absent {}
    }

    /// `AudioProcessingEvent.inputBuffer`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioProcessingEvent.inputBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "inputBuffer", throws))]
    pub fn input_buffer(&self) -> Result<AudioBuffer, JsError> {
        match self.absent {}
    }

    /// `AudioProcessingEvent.outputBuffer`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioProcessingEvent.outputBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "outputBuffer", throws))]
    pub fn output_buffer(&self) -> Result<AudioBuffer, JsError> {
        match self.absent {}
    }
}

/// `BiquadFilterNode`: [MDN](https://developer.mozilla.org/docs/Web/API/BiquadFilterNode).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "BiquadFilterNode"))]
pub struct BiquadFilterNode {
    pub(in crate::web::sys) parent: AudioNode,
}

impl std::ops::Deref for BiquadFilterNode {
    type Target = AudioNode;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AudioNode {
        &self.parent
    }
}

impl Clone for BiquadFilterNode {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BiquadFilterNode {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BiquadFilterNode {}

impl Handle for BiquadFilterNode {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BiquadFilterNode {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "BiquadFilterNode"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
