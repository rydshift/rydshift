// What `webcodecs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `AudioEncoder`: [MDN](https://developer.mozilla.org/docs/Web/API/AudioEncoder).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioEncoder`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AudioEncoder"))]
pub struct AudioEncoder {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for AudioEncoder {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for AudioEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AudioEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AudioEncoder {}

impl Handle for AudioEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AudioEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AudioEncoder"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AudioEncoder {
    /// `new AudioEncoder(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioEncoder.AudioEncoder`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "AudioEncoder", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::AudioEncoder,
        init: &AudioEncoderInit,
    ) -> Result<AudioEncoder, JsError> {
        let _ = (feature, init);
        match scope.absent {}
    }

    /// `AudioEncoder.state`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioEncoder.state`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "state"))]
    pub fn state(&self) -> CodecState {
        match self.absent {}
    }

    /// `AudioEncoder.encodeQueueSize`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioEncoder.encodeQueueSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "encodeQueueSize"))]
    pub fn encode_queue_size(&self) -> u32 {
        match self.absent {}
    }

    /// `AudioEncoder.ondequeue`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioEncoder.dequeue_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ondequeue"))]
    pub fn ondequeue(&self, feature: crate::web::sys::features::AudioEncoderOndequeue) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `AudioEncoder.ondequeue`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioEncoder.dequeue_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ondequeue"))]
    pub fn set_ondequeue(
        &self,
        feature: crate::web::sys::features::AudioEncoderOndequeue,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `AudioEncoder.configure`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioEncoder.configure`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "configure", throws))]
    pub fn configure(&self, config: &AudioEncoderConfig) -> Result<(), AudioEncoderConfigureError> {
        let _ = config;
        match self.absent {}
    }

    /// `AudioEncoder.encode`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioEncoder.encode`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "encode", throws))]
    pub fn encode(&self, data: &AudioData) -> Result<(), AudioEncoderEncodeError> {
        let _ = data;
        match self.absent {}
    }

    /// `AudioEncoder.flush`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioEncoder.flush`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "flush", throws, promise))]
    pub fn flush(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `AudioEncoder.reset`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioEncoder.reset`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reset", throws))]
    pub fn reset(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `AudioEncoder.close`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioEncoder.close`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close", throws))]
    pub fn close(&self) -> Result<(), JsError> {
        match self.absent {}
    }
}

impl AudioEncoder {
    /// `AudioEncoder.isConfigSupported`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioEncoder.isConfigSupported_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "AudioEncoder.isConfigSupported", throws, promise)
    )]
    pub fn is_config_supported(
        scope: &Global,
        feature: crate::web::sys::features::AudioEncoder,
        config: &AudioEncoderConfig,
    ) -> Promised<Result<AudioEncoderSupport, JsError>> {
        let _ = (feature, config);
        match scope.absent {}
    }
}
