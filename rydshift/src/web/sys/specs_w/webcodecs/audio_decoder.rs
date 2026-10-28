// What `webcodecs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `AudioDecoder`: [MDN](https://developer.mozilla.org/docs/Web/API/AudioDecoder).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioDecoder`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AudioDecoder"))]
pub struct AudioDecoder {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for AudioDecoder {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for AudioDecoder {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AudioDecoder {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AudioDecoder {}

impl Handle for AudioDecoder {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AudioDecoder {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AudioDecoder"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AudioDecoder {
    /// `new AudioDecoder(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioDecoder.AudioDecoder`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "AudioDecoder", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::AudioDecoder,
        init: &AudioDecoderInit,
    ) -> Result<AudioDecoder, JsError> {
        let _ = (feature, init);
        match scope.absent {}
    }

    /// `AudioDecoder.state`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioDecoder.state`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "state"))]
    pub fn state(&self) -> CodecState {
        match self.absent {}
    }

    /// `AudioDecoder.decodeQueueSize`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioDecoder.decodeQueueSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "decodeQueueSize"))]
    pub fn decode_queue_size(&self) -> u32 {
        match self.absent {}
    }

    /// `AudioDecoder.ondequeue`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioDecoder.dequeue_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ondequeue"))]
    pub fn ondequeue(&self, feature: crate::web::sys::features::AudioDecoderOndequeue) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `AudioDecoder.ondequeue`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioDecoder.dequeue_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ondequeue"))]
    pub fn set_ondequeue(
        &self,
        feature: crate::web::sys::features::AudioDecoderOndequeue,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `AudioDecoder.configure`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioDecoder.configure`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "configure", throws))]
    pub fn configure(&self, config: &AudioDecoderConfig) -> Result<(), AudioDecoderConfigureError> {
        let _ = config;
        match self.absent {}
    }

    /// `AudioDecoder.decode`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioDecoder.decode`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "decode", throws))]
    pub fn decode(&self, chunk: &EncodedAudioChunk) -> Result<(), AudioDecoderDecodeError> {
        let _ = chunk;
        match self.absent {}
    }

    /// `AudioDecoder.flush`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioDecoder.flush`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "flush", throws, promise))]
    pub fn flush(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `AudioDecoder.reset`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioDecoder.reset`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reset", throws))]
    pub fn reset(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `AudioDecoder.close`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioDecoder.close`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close", throws))]
    pub fn close(&self) -> Result<(), JsError> {
        match self.absent {}
    }
}

impl AudioDecoder {
    /// `AudioDecoder.isConfigSupported`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioDecoder.isConfigSupported_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "AudioDecoder.isConfigSupported", throws, promise)
    )]
    pub fn is_config_supported(
        scope: &Global,
        feature: crate::web::sys::features::AudioDecoder,
        config: &AudioDecoderConfig,
    ) -> Promised<Result<AudioDecoderSupport, JsError>> {
        let _ = (feature, config);
        match scope.absent {}
    }
}
