// What `webcodecs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `VideoEncoder`: [MDN](https://developer.mozilla.org/docs/Web/API/VideoEncoder).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "VideoEncoder"))]
pub struct VideoEncoder {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for VideoEncoder {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for VideoEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for VideoEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for VideoEncoder {}

impl Handle for VideoEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for VideoEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "VideoEncoder"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl VideoEncoder {
    /// `new VideoEncoder(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.VideoEncoder`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "VideoEncoder", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::VideoEncoder,
        init: &VideoEncoderInit,
    ) -> Result<VideoEncoder, JsError> {
        let _ = (feature, init);
        match scope.absent {}
    }

    /// `VideoEncoder.state`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.state`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "state"))]
    pub fn state(&self) -> CodecState {
        match self.absent {}
    }

    /// `VideoEncoder.encodeQueueSize`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.encodeQueueSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "encodeQueueSize"))]
    pub fn encode_queue_size(&self) -> u32 {
        match self.absent {}
    }

    /// `VideoEncoder.ondequeue`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.dequeue_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ondequeue"))]
    pub fn ondequeue(&self, feature: crate::web::sys::features::VideoEncoderOndequeue) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `VideoEncoder.ondequeue`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.dequeue_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ondequeue"))]
    pub fn set_ondequeue(
        &self,
        feature: crate::web::sys::features::VideoEncoderOndequeue,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `VideoEncoder.configure`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.configure`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "configure", throws))]
    pub fn configure(&self, config: &VideoEncoderConfig) -> Result<(), VideoEncoderConfigureError> {
        let _ = config;
        match self.absent {}
    }

    /// `VideoEncoder.encode`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.encode`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "encode", throws))]
    pub fn encode(&self, frame: &VideoFrame) -> Result<(), VideoEncoderEncodeError> {
        let _ = frame;
        match self.absent {}
    }

    /// `VideoEncoder.encode`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.encode`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "encode", throws))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(method = "flush", throws, promise))]
    pub fn flush(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `VideoEncoder.reset`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder.reset`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reset", throws))]
    pub fn reset(&self) -> Result<(), JsError> {
        match self.absent {}
    }
}
