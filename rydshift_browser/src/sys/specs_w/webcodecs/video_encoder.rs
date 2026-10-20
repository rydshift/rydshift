// What `webcodecs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `VideoEncoder`: [MDN](https://developer.mozilla.org/docs/Web/API/VideoEncoder).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder`).
#[cfg_attr(rydshift, rydshift::host(interface = "VideoEncoder"))]
pub struct VideoEncoder {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for VideoEncoder {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for VideoEncoder {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for VideoEncoder {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for VideoEncoder {}

impl Handle for VideoEncoder {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for VideoEncoder {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "VideoEncoder"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl VideoEncoder {
    /// `new VideoEncoder(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.VideoEncoder`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "VideoEncoder", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::features::VideoEncoder,
        init: &VideoEncoderInit,
    ) -> Result<VideoEncoder, JsError> {
        let _ = (feature, init);
        match scope.absent {}
    }

    /// `VideoEncoder.state`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.state`).
    #[cfg_attr(rydshift, rydshift::host(getter = "state"))]
    pub fn state(&self) -> CodecState {
        match self.absent {}
    }

    /// `VideoEncoder.encodeQueueSize`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.encodeQueueSize`).
    #[cfg_attr(rydshift, rydshift::host(getter = "encodeQueueSize"))]
    pub fn encode_queue_size(&self) -> u32 {
        match self.absent {}
    }

    /// `VideoEncoder.ondequeue`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.dequeue_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ondequeue"))]
    pub fn ondequeue(&self, feature: crate::features::VideoEncoderOndequeue) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `VideoEncoder.ondequeue`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.dequeue_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ondequeue"))]
    pub fn set_ondequeue(
        &self,
        feature: crate::features::VideoEncoderOndequeue,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `VideoEncoder.configure`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.configure`).
    #[cfg_attr(rydshift, rydshift::host(method = "configure", throws))]
    pub fn configure(&self, config: &VideoEncoderConfig) -> Result<(), VideoEncoderConfigureError> {
        let _ = config;
        match self.absent {}
    }

    /// `VideoEncoder.encode`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.encode`).
    #[cfg_attr(rydshift, rydshift::host(method = "encode", throws))]
    pub fn encode(&self, frame: &VideoFrame) -> Result<(), VideoEncoderEncodeError> {
        let _ = frame;
        match self.absent {}
    }

    /// `VideoEncoder.encode`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.encode`).
    #[cfg_attr(rydshift, rydshift::host(method = "encode", throws))]
    pub fn encode_with_options(
        &self,
        frame: &VideoFrame,
        options: &VideoEncoderEncodeOptions,
    ) -> Result<(), VideoEncoderEncodeError> {
        let _ = (frame, options);
        match self.absent {}
    }

    /// `VideoEncoder.flush`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.flush`).
    #[cfg_attr(rydshift, rydshift::host(method = "flush", throws, promise))]
    pub fn flush(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `VideoEncoder.reset`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.reset`).
    #[cfg_attr(rydshift, rydshift::host(method = "reset", throws))]
    pub fn reset(&self) -> Result<(), JsError> {
        match self.absent {}
    }
}

impl VideoEncoder {
    /// `VideoEncoder.close`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.close`).
    #[cfg_attr(rydshift, rydshift::host(method = "close", throws))]
    pub fn close(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `VideoEncoder.isConfigSupported`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.isConfigSupported_static`).
    #[cfg_attr(
        rydshift,
        rydshift::host(static_method = "VideoEncoder.isConfigSupported", throws, promise)
    )]
    pub fn is_config_supported(
        scope: &Global,
        feature: crate::features::VideoEncoder,
        config: &VideoEncoderConfig,
    ) -> Promised<Result<VideoEncoderSupport, JsError>> {
        let _ = (feature, config);
        match scope.absent {}
    }
}
