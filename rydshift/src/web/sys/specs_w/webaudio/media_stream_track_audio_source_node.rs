// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `MediaStreamTrackAudioSourceNode`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaStreamTrackAudioSourceNode).
/// Shipped by Gecko, not by every engine (browser-compat-data `api.MediaStreamTrackAudioSourceNode`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "MediaStreamTrackAudioSourceNode")
)]
pub struct MediaStreamTrackAudioSourceNode {
    pub(in crate::web::sys) parent: AudioNode,
}

impl std::ops::Deref for MediaStreamTrackAudioSourceNode {
    type Target = AudioNode;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AudioNode {
        &self.parent
    }
}

impl Clone for MediaStreamTrackAudioSourceNode {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaStreamTrackAudioSourceNode {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaStreamTrackAudioSourceNode {}

impl Handle for MediaStreamTrackAudioSourceNode {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaStreamTrackAudioSourceNode {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "MediaStreamTrackAudioSourceNode")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaStreamTrackAudioSourceNode {
    /// `new MediaStreamTrackAudioSourceNode(..)`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.MediaStreamTrackAudioSourceNode.MediaStreamTrackAudioSourceNode`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "MediaStreamTrackAudioSourceNode", throws)
    )]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::MediaStreamTrackAudioSourceNode,
        context: &AudioContext,
        options: &MediaStreamTrackAudioSourceOptions,
    ) -> Result<MediaStreamTrackAudioSourceNode, InvalidStateError> {
        let _ = (feature, context, options);
        match scope.absent {}
    }
}

/// `OscillatorNode`: [MDN](https://developer.mozilla.org/docs/Web/API/OscillatorNode).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "OscillatorNode"))]
pub struct OscillatorNode {
    pub(in crate::web::sys) parent: AudioScheduledSourceNode,
}

impl std::ops::Deref for OscillatorNode {
    type Target = AudioScheduledSourceNode;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AudioScheduledSourceNode {
        &self.parent
    }
}

impl Clone for OscillatorNode {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for OscillatorNode {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for OscillatorNode {}

impl Handle for OscillatorNode {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for OscillatorNode {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "OscillatorNode"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl OscillatorNode {
    /// `new OscillatorNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "OscillatorNode", throws))]
    pub fn new(scope: &Window, context: &BaseAudioContext) -> Result<OscillatorNode, JsError> {
        let _ = context;
        match scope.absent {}
    }

    /// `new OscillatorNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "OscillatorNode", throws))]
    pub fn new_with_options(
        scope: &Window,
        context: &BaseAudioContext,
        options: &OscillatorOptions,
    ) -> Result<OscillatorNode, JsError> {
        let _ = (context, options);
        match scope.absent {}
    }

    /// `OscillatorNode.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> OscillatorType {
        match self.absent {}
    }

    /// `OscillatorNode.type`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "type"))]
    pub fn set_type_(&self, value: OscillatorType) {
        let _ = value;
        match self.absent {}
    }

    /// `OscillatorNode.frequency`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "frequency"))]
    pub fn frequency(&self) -> AudioParam {
        match self.absent {}
    }

    /// `OscillatorNode.detune`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "detune"))]
    pub fn detune(&self) -> AudioParam {
        match self.absent {}
    }

    /// `OscillatorNode.setPeriodicWave`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setPeriodicWave"))]
    pub fn set_periodic_wave(&self, periodic_wave: &PeriodicWave) {
        let _ = periodic_wave;
        match self.absent {}
    }
}
