// What `webcodecs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `VideoDecoder`: [MDN](https://developer.mozilla.org/docs/Web/API/VideoDecoder).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoDecoder`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "VideoDecoder"))]
pub struct VideoDecoder {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for VideoDecoder {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for VideoDecoder {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for VideoDecoder {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for VideoDecoder {}

impl Handle for VideoDecoder {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for VideoDecoder {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "VideoDecoder"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl VideoDecoder {
    /// `new VideoDecoder(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoDecoder.VideoDecoder`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "VideoDecoder", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::VideoDecoder,
        init: &VideoDecoderInit,
    ) -> Result<VideoDecoder, JsError> {
        let _ = (feature, init);
        match scope.absent {}
    }

    /// `VideoDecoder.state`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoDecoder.state`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "state"))]
    pub fn state(&self) -> CodecState {
        match self.absent {}
    }

    /// `VideoDecoder.decodeQueueSize`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoDecoder.decodeQueueSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "decodeQueueSize"))]
    pub fn decode_queue_size(&self) -> u32 {
        match self.absent {}
    }

    /// `VideoDecoder.ondequeue`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoDecoder.dequeue_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ondequeue"))]
    pub fn ondequeue(&self, feature: crate::web::sys::features::VideoDecoderOndequeue) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `VideoDecoder.ondequeue`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoDecoder.dequeue_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ondequeue"))]
    pub fn set_ondequeue(
        &self,
        feature: crate::web::sys::features::VideoDecoderOndequeue,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `VideoDecoder.configure`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoDecoder.configure`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "configure", throws))]
    pub fn configure(&self, config: &VideoDecoderConfig) -> Result<(), VideoDecoderConfigureError> {
        let _ = config;
        match self.absent {}
    }

    /// `VideoDecoder.decode`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoDecoder.decode`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "decode", throws))]
    pub fn decode(&self, chunk: &EncodedVideoChunk) -> Result<(), VideoDecoderDecodeError> {
        let _ = chunk;
        match self.absent {}
    }

    /// `VideoDecoder.flush`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoDecoder.flush`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "flush", throws, promise))]
    pub fn flush(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `VideoDecoder.reset`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoDecoder.reset`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reset", throws))]
    pub fn reset(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `VideoDecoder.close`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoDecoder.close`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close", throws))]
    pub fn close(&self) -> Result<(), JsError> {
        match self.absent {}
    }
}

impl VideoDecoder {
    /// `VideoDecoder.isConfigSupported`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoDecoder.isConfigSupported_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "VideoDecoder.isConfigSupported", throws, promise)
    )]
    pub fn is_config_supported(
        scope: &Global,
        feature: crate::web::sys::features::VideoDecoder,
        config: &VideoDecoderConfig,
    ) -> Promised<Result<VideoDecoderSupport, JsError>> {
        let _ = (feature, config);
        match scope.absent {}
    }
}
